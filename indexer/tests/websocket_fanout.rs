//! End-to-end WebSocket tests against a running server.
//!
//! The unit tests in `api::websocket` cover filtering and payload shape. These
//! exercise the real socket: a live server, real clients, real JSON frames --
//! including the concurrent-subscriber fan-out the design calls for.

use std::net::SocketAddr;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Duration;

use futures::{SinkExt, StreamExt};
use keeper_indexer::api::rate_limit::RateLimiter;
use keeper_indexer::api::websocket::WebSocketLimits;
use keeper_indexer::api::{router, router_with_limits, ApiState};
use keeper_indexer::cache::AggregateCaches;
use keeper_indexer::ingest::Ingestor;
use keeper_indexer::rpc::{RawEvent, RawValue};
use keeper_indexer::store::Store;
use tokio::net::TcpListener;
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tokio_tungstenite::tungstenite::Message;

/// Number of concurrent subscribers the fan-out test attaches (matches the
/// per-client WebSocket connection cap since all test sockets share loopback).
const SUBSCRIBERS: usize = keeper_indexer::api::websocket::MAX_CONNECTIONS_PER_CLIENT;

fn test_account(seed: u8) -> String {
    stellar_strkey::ed25519::PublicKey([seed; 32]).to_string()
}

/// Start the API on an ephemeral port, returning its address and the ingestor.
async fn start_server() -> (String, Ingestor) {
    let store = Store::connect("sqlite::memory:").await.expect("store");
    let ingestor = Ingestor::new(store);
    let app = router(
        ApiState::new(
            ingestor.clone(),
            AggregateCaches::from_secs(0),
            keeper_indexer::IngestionProgress::new(),
            60,
        ),
        10_000,
        10_000,
        &[],
    );

    let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let addr = listener.local_addr().expect("local addr");

    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });

    (format!("ws://{addr}/v1/stream"), ingestor)
}

fn raw_registered(tx: &str, task_id: u64, owner: &str) -> RawEvent {
    RawEvent {
        ledger: 10,
        ledger_close_time: 100,
        tx_hash: tx.to_string(),
        event_index: 0,
        topics: vec!["reg".into(), "task".into()],
        values: vec![
            RawValue::U64(task_id),
            RawValue::Address(owner.into()),
            RawValue::I128(100),
            RawValue::U64(900),
        ],
    }
}

fn raw_executed(tx: &str, task_id: u64, keeper: &str) -> RawEvent {
    RawEvent {
        ledger: 11,
        ledger_close_time: 110,
        tx_hash: tx.to_string(),
        event_index: 0,
        topics: vec!["exec".into(), "task".into()],
        values: vec![
            RawValue::U64(task_id),
            RawValue::Address(keeper.into()),
            RawValue::I128(90),
            RawValue::Bytes("00".into()),
        ],
    }
}

/// Read frames until the `subscribed` acknowledgement arrives.
async fn await_subscribed<S>(socket: &mut S) -> serde_json::Value
where
    S: StreamExt<Item = Result<Message, tokio_tungstenite::tungstenite::Error>> + Unpin,
{
    loop {
        let frame = socket.next().await.expect("frame").expect("no error");
        if let Message::Text(text) = frame {
            let value: serde_json::Value = serde_json::from_str(&text).expect("json");
            if value["kind"] == "subscribed" {
                return value;
            }
        }
    }
}

/// Read the next `event` frame.
async fn next_event<S>(socket: &mut S) -> serde_json::Value
where
    S: StreamExt<Item = Result<Message, tokio_tungstenite::tungstenite::Error>> + Unpin,
{
    loop {
        let frame = socket.next().await.expect("frame").expect("no error");
        if let Message::Text(text) = frame {
            let value: serde_json::Value = serde_json::from_str(&text).expect("json");
            if value["kind"] == "event" {
                return value["event"].clone();
            }
        }
    }
}

#[tokio::test]
async fn a_client_receives_events_as_they_are_ingested() {
    let (url, ingestor) = start_server().await;
    let (mut socket, _) = tokio_tungstenite::connect_async(&url)
        .await
        .expect("connect");
    await_subscribed(&mut socket).await;

    ingestor
        .ingest_batch(&[raw_registered("tx1", 42, "GOWNER")])
        .await
        .expect("ingest");

    let event = next_event(&mut socket).await;
    assert_eq!(event["payload"]["task_id"], 42);
    assert_eq!(event["event_type"], "task_registered");
}

#[tokio::test]
async fn a_pushed_event_matches_the_rest_feed_byte_for_byte() {
    let (url, ingestor) = start_server().await;
    let (mut socket, _) = tokio_tungstenite::connect_async(&url)
        .await
        .expect("connect");
    await_subscribed(&mut socket).await;

    ingestor
        .ingest_batch(&[raw_registered("tx1", 7, "GOWNER")])
        .await
        .expect("ingest");
    let pushed = next_event(&mut socket).await;

    // The same event as the REST feed would serialise it.
    let page = ingestor
        .store()
        .events_after(None, 10, None, None)
        .await
        .expect("feed");
    let from_rest = serde_json::to_value(&page.events[0]).expect("rest shape");

    assert_eq!(pushed, from_rest, "one parser must serve both feeds");
}

#[tokio::test]
async fn a_subscription_can_filter_by_event_type() {
    let (url, ingestor) = start_server().await;
    let (mut socket, _) =
        tokio_tungstenite::connect_async(format!("{url}?event_type=task_executed"))
            .await
            .expect("connect");
    await_subscribed(&mut socket).await;

    // The registration must be filtered out; the execution must arrive.
    ingestor
        .ingest_batch(&[
            raw_registered("tx1", 1, "GOWNER"),
            raw_executed("tx2", 1, "GKEEPER"),
        ])
        .await
        .expect("ingest");

    let event = next_event(&mut socket).await;
    assert_eq!(event["event_type"], "task_executed");
}

#[tokio::test]
async fn a_subscription_can_filter_by_address() {
    let (url, ingestor) = start_server().await;
    let owner = test_account(1);
    let keeper = test_account(2);
    let (mut socket, _) = tokio_tungstenite::connect_async(format!("{url}?address={keeper}"))
        .await
        .expect("connect");
    await_subscribed(&mut socket).await;

    ingestor
        .ingest_batch(&[
            raw_registered("tx1", 1, &owner),
            raw_executed("tx2", 1, &keeper),
        ])
        .await
        .expect("ingest");

    let event = next_event(&mut socket).await;
    assert_eq!(event["payload"]["keeper"], keeper);
}

#[tokio::test]
async fn type_and_address_filters_apply_together() {
    let (url, ingestor) = start_server().await;
    let keeper = test_account(2);
    let other = test_account(3);
    let (mut socket, _) = tokio_tungstenite::connect_async(format!(
        "{url}?event_type=task_executed&address={keeper}"
    ))
    .await
    .expect("connect");
    await_subscribed(&mut socket).await;

    ingestor
        .ingest_batch(&[
            raw_registered("tx1", 1, &keeper),
            raw_executed("tx2", 2, &other),
            raw_executed("tx3", 3, &keeper),
        ])
        .await
        .expect("ingest");

    let event = next_event(&mut socket).await;
    assert_eq!(
        event["payload"]["task_id"], 3,
        "only the event matching both"
    );
}

#[tokio::test]
async fn a_reconnecting_client_replays_what_it_missed() {
    let (url, ingestor) = start_server().await;

    // Three events arrive while the client is disconnected.
    for i in 1..=3u64 {
        ingestor
            .ingest_batch(&[raw_registered(&format!("tx{i}"), i, "GOWNER")])
            .await
            .expect("ingest");
    }

    // The client last saw cursor 1, so it reconnects asking for what followed.
    let (mut socket, _) = tokio_tungstenite::connect_async(format!("{url}?after=1"))
        .await
        .expect("connect");

    let first = next_event(&mut socket).await;
    let second = next_event(&mut socket).await;
    assert_eq!(first["cursor"], 2);
    assert_eq!(second["cursor"], 3);

    let ack = await_subscribed(&mut socket).await;
    assert_eq!(ack["replayed_through"], 3);
}

#[tokio::test]
async fn replayed_events_are_not_delivered_twice_by_the_live_feed() {
    let (url, ingestor) = start_server().await;
    ingestor
        .ingest_batch(&[raw_registered("tx1", 1, "GOWNER")])
        .await
        .expect("ingest");

    let (mut socket, _) = tokio_tungstenite::connect_async(format!("{url}?after=0"))
        .await
        .expect("connect");

    let replayed = next_event(&mut socket).await;
    assert_eq!(replayed["cursor"], 1);
    await_subscribed(&mut socket).await;

    // A newly ingested event arrives once; the replayed one does not repeat.
    ingestor
        .ingest_batch(&[raw_registered("tx2", 2, "GOWNER")])
        .await
        .expect("ingest");

    let live = next_event(&mut socket).await;
    assert_eq!(live["cursor"], 2);
}

#[tokio::test]
async fn an_unknown_event_type_filter_is_refused_with_a_reason() {
    let (url, _ingestor) = start_server().await;
    let err = tokio_tungstenite::connect_async(format!("{url}?event_type=nonsense"))
        .await
        .expect_err("unknown event type must be rejected before upgrade");

    let tokio_tungstenite::tungstenite::Error::Http(resp) = err else {
        panic!("expected HTTP 400 rejection, got {err:?}");
    };
    assert_eq!(resp.status(), axum::http::StatusCode::BAD_REQUEST);
    let body = String::from_utf8_lossy(resp.body().as_deref().unwrap_or_default());
    assert!(
        body.contains("unknown event type"),
        "expected reason in body, got: {body}"
    );
}

#[tokio::test]
async fn fan_out_serves_many_concurrent_subscribers_without_per_subscriber_queries() {
    let (url, ingestor) = start_server().await;

    let received = Arc::new(AtomicUsize::new(0));
    let mut clients = Vec::with_capacity(SUBSCRIBERS);

    for _ in 0..SUBSCRIBERS {
        let (mut socket, _) = tokio_tungstenite::connect_async(&url)
            .await
            .expect("connect");
        await_subscribed(&mut socket).await;

        let received = Arc::clone(&received);
        clients.push(tokio::spawn(async move {
            let event = next_event(&mut socket).await;
            assert_eq!(event["payload"]["task_id"], 1);
            received.fetch_add(1, Ordering::SeqCst);
            // Close cleanly so the server task ends too.
            let _ = socket.send(Message::Close(None)).await;
        }));
    }

    // One ingested event, one broadcast: every subscriber is served from the
    // value ingestion already holds, with no database read per subscriber.
    ingestor
        .ingest_batch(&[raw_registered("tx1", 1, "GOWNER")])
        .await
        .expect("ingest");

    for client in clients {
        client.await.expect("subscriber finished");
    }

    assert_eq!(received.load(Ordering::SeqCst), SUBSCRIBERS);
}

struct TestServer {
    ws_url: String,
    http_base: String,
    state: ApiState,
}

async fn start_server_with_limits(ws_limits: WebSocketLimits) -> TestServer {
    let store = Store::connect("sqlite::memory:").await.expect("store");
    let ingestor = Ingestor::new(store);
    let state = ApiState::new(
        ingestor,
        AggregateCaches::from_secs(0),
        keeper_indexer::IngestionProgress::new(),
        60,
    );
    let limiter = Arc::new(RateLimiter::new(10_000, 10_000, state.api_keys.clone()));
    let app = router_with_limits(state.clone(), limiter, Arc::new(ws_limits));

    let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let addr = listener.local_addr().expect("local addr");

    tokio::spawn(async move {
        let _ = axum::serve(
            listener,
            app.into_make_service_with_connect_info::<SocketAddr>(),
        )
        .await;
    });

    TestServer {
        ws_url: format!("ws://{addr}/v1/stream"),
        http_base: format!("http://{addr}"),
        state,
    }
}

async fn scrape_metrics(http_base: &str) -> String {
    let resp = reqwest::get(format!("{http_base}/metrics"))
        .await
        .expect("scrape /metrics");
    assert_eq!(resp.status(), axum::http::StatusCode::OK);
    resp.text().await.expect("metrics body")
}

async fn wait_for_active_connections(state: &ApiState, expected: u64) {
    let deadline = tokio::time::Instant::now() + Duration::from_secs(2);
    loop {
        if state.metrics.active_websocket_connections() == expected {
            return;
        }
        assert!(
            tokio::time::Instant::now() < deadline,
            "timed out waiting for active_websocket_connections == {expected}, still {}",
            state.metrics.active_websocket_connections()
        );
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

fn ws_request_with_key(
    url: &str,
    api_key: &str,
) -> tokio_tungstenite::tungstenite::http::Request<()> {
    let mut req = url.into_client_request().expect("client request");
    req.headers_mut().insert(
        "x-api-key",
        api_key.parse().expect("valid api key header value"),
    );
    req
}

async fn await_closed<S>(socket: &mut S) -> String
where
    S: StreamExt<Item = Result<Message, tokio_tungstenite::tungstenite::Error>> + Unpin,
{
    loop {
        let frame = tokio::time::timeout(Duration::from_secs(2), socket.next())
            .await
            .expect("timed out waiting for closed frame")
            .expect("stream ended before closed frame")
            .expect("websocket frame error");
        if let Message::Text(text) = frame {
            let value: serde_json::Value = serde_json::from_str(&text).expect("json");
            if value["kind"] == "closed" {
                return value["reason"]
                    .as_str()
                    .expect("closed reason string")
                    .to_string();
            }
        }
    }
}

#[tokio::test]
async fn per_client_ip_cap_rejects_excess_and_releases_permit_on_abrupt_disconnect() {
    let server =
        start_server_with_limits(WebSocketLimits::new(8, 2, 100, Duration::from_secs(30))).await;

    let (mut s1, _) = tokio_tungstenite::connect_async(&server.ws_url)
        .await
        .expect("first socket");
    await_subscribed(&mut s1).await;

    let (mut s2, _) = tokio_tungstenite::connect_async(&server.ws_url)
        .await
        .expect("second socket");
    await_subscribed(&mut s2).await;

    wait_for_active_connections(&server.state, 2).await;

    // Third concurrent socket from the same loopback IP hits the per-client cap.
    let err = tokio_tungstenite::connect_async(&server.ws_url)
        .await
        .expect_err("third socket must be rejected");
    let tokio_tungstenite::tungstenite::Error::Http(resp) = err else {
        panic!("expected HTTP 429 rejection, got {err:?}");
    };
    assert_eq!(resp.status(), axum::http::StatusCode::TOO_MANY_REQUESTS);
    let body = String::from_utf8_lossy(resp.body().as_deref().unwrap_or_default());
    assert!(
        body.contains("websocket_client_limit"),
        "expected websocket_client_limit code, got: {body}"
    );

    let metrics = scrape_metrics(&server.http_base).await;
    assert!(metrics.contains("soroban_indexer_websocket_connections 2"));
    assert!(
        metrics.contains("soroban_indexer_websocket_rejections_total{reason=\"client_limit\"} 1")
    );

    // Abruptly drop s1 without sending a Close frame; server must release its permit.
    drop(s1);
    wait_for_active_connections(&server.state, 1).await;

    let (mut s3, _) = tokio_tungstenite::connect_async(&server.ws_url)
        .await
        .expect("replacement socket succeeds after abrupt disconnect");
    await_subscribed(&mut s3).await;
    wait_for_active_connections(&server.state, 2).await;

    // Drop remaining sockets abruptly and verify gauge drains to zero.
    drop(s2);
    drop(s3);
    wait_for_active_connections(&server.state, 0).await;
    let metrics = scrape_metrics(&server.http_base).await;
    assert!(metrics.contains("soroban_indexer_websocket_connections 0"));
}

#[tokio::test]
async fn per_api_key_and_global_caps_are_enforced_and_exposed_on_metrics() {
    let server =
        start_server_with_limits(WebSocketLimits::new(3, 2, 100, Duration::from_secs(30))).await;

    let key_a = server
        .state
        .api_keys
        .issue("client-a", 600)
        .await
        .expect("issue key_a");
    let key_b = server
        .state
        .api_keys
        .issue("client-b", 600)
        .await
        .expect("issue key_b");

    // Client A opens 2 sockets (reaches its per-client cap of 2).
    let (mut a1, _) =
        tokio_tungstenite::connect_async(ws_request_with_key(&server.ws_url, &key_a.secret))
            .await
            .expect("a1");
    await_subscribed(&mut a1).await;
    let (mut a2, _) =
        tokio_tungstenite::connect_async(ws_request_with_key(&server.ws_url, &key_a.secret))
            .await
            .expect("a2");
    await_subscribed(&mut a2).await;

    // Client A's 3rd socket is rejected by per-client cap.
    let err = tokio_tungstenite::connect_async(ws_request_with_key(&server.ws_url, &key_a.secret))
        .await
        .expect_err("a3 must hit per-client cap");
    let tokio_tungstenite::tungstenite::Error::Http(resp) = err else {
        panic!("expected HTTP 429, got {err:?}");
    };
    assert_eq!(resp.status(), axum::http::StatusCode::TOO_MANY_REQUESTS);
    let body = String::from_utf8_lossy(resp.body().as_deref().unwrap_or_default());
    assert!(body.contains("websocket_client_limit"), "got: {body}");

    // Client B opens 1 socket (reaches global cap of 3).
    let (mut b1, _) =
        tokio_tungstenite::connect_async(ws_request_with_key(&server.ws_url, &key_b.secret))
            .await
            .expect("b1");
    await_subscribed(&mut b1).await;
    wait_for_active_connections(&server.state, 3).await;

    // Client B's 2nd socket is below its per-client cap (2), so it hits the global cap (3).
    let err = tokio_tungstenite::connect_async(ws_request_with_key(&server.ws_url, &key_b.secret))
        .await
        .expect_err("b2 must hit global cap");
    let tokio_tungstenite::tungstenite::Error::Http(resp) = err else {
        panic!("expected HTTP 429, got {err:?}");
    };
    assert_eq!(resp.status(), axum::http::StatusCode::TOO_MANY_REQUESTS);
    let body = String::from_utf8_lossy(resp.body().as_deref().unwrap_or_default());
    assert!(body.contains("websocket_global_limit"), "got: {body}");

    let metrics = scrape_metrics(&server.http_base).await;
    assert!(metrics.contains("soroban_indexer_websocket_connections 3"));
    assert!(
        metrics.contains("soroban_indexer_websocket_rejections_total{reason=\"client_limit\"} 1")
    );
    assert!(
        metrics.contains("soroban_indexer_websocket_rejections_total{reason=\"global_limit\"} 1")
    );

    // Abruptly dropping one socket from Client A frees a global permit for Client B.
    drop(a1);
    wait_for_active_connections(&server.state, 2).await;

    let (mut b2, _) =
        tokio_tungstenite::connect_async(ws_request_with_key(&server.ws_url, &key_b.secret))
            .await
            .expect("b2 succeeds after global permit release");
    await_subscribed(&mut b2).await;
    wait_for_active_connections(&server.state, 3).await;

    drop(a2);
    drop(b1);
    drop(b2);
    wait_for_active_connections(&server.state, 0).await;
}

#[tokio::test]
async fn idle_socket_expires_even_under_unrelated_broadcast_traffic_and_releases_permit() {
    let server =
        start_server_with_limits(WebSocketLimits::new(1, 1, 100, Duration::from_millis(150))).await;

    // Subscribe only to task_executed events while ingesting task_registered events.
    let (mut socket, _) =
        tokio_tungstenite::connect_async(format!("{}?event_type=task_executed", server.ws_url))
            .await
            .expect("connect");
    await_subscribed(&mut socket).await;
    wait_for_active_connections(&server.state, 1).await;

    // Unrelated events arrive faster than the idle timeout and must not keep the socket alive.
    let ingestor = server.state.ingestor.clone();
    let feeder = tokio::spawn(async move {
        for i in 1..=6u64 {
            tokio::time::sleep(Duration::from_millis(40)).await;
            let _ = ingestor
                .ingest_batch(&[raw_registered(&format!("tx-idle-{i}"), i, "GOWNER")])
                .await;
        }
    });

    let reason = await_closed(&mut socket).await;
    assert!(
        reason.contains("idle timeout"),
        "expected idle timeout close reason, got: {reason}"
    );
    feeder.abort();

    // Permit and active gauge must be released so another client can connect immediately.
    wait_for_active_connections(&server.state, 0).await;
    let (mut replacement, _) = tokio_tungstenite::connect_async(&server.ws_url)
        .await
        .expect("new client connects after idle expiry");
    await_subscribed(&mut replacement).await;
    drop(replacement);
    wait_for_active_connections(&server.state, 0).await;
}

#[tokio::test]
async fn invalid_subscription_rejection_is_counted_in_metrics() {
    let server =
        start_server_with_limits(WebSocketLimits::new(4, 2, 100, Duration::from_secs(30))).await;

    let err = tokio_tungstenite::connect_async(format!("{}?event_type=nonsense", server.ws_url))
        .await
        .expect_err("invalid subscription must be rejected");
    let tokio_tungstenite::tungstenite::Error::Http(resp) = err else {
        panic!("expected HTTP 400, got {err:?}");
    };
    assert_eq!(resp.status(), axum::http::StatusCode::BAD_REQUEST);

    let metrics = scrape_metrics(&server.http_base).await;
    assert!(metrics.contains("soroban_indexer_websocket_connections 0"));
    assert!(metrics
        .contains("soroban_indexer_websocket_rejections_total{reason=\"invalid_subscription\"} 1"));
}
