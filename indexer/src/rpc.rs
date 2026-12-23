//! The Soroban RPC surface the indexer depends on.
//!
//! Ingestion is defined against the [`EventSource`] trait rather than a
//! concrete HTTP client, so backfill and steady-state polling can both be
//! tested deterministically against a fixture source. The design document
//! chose polling `getEvents` -- the same mechanism the keeper-bot already
//! uses -- over a streaming subscription, because no Soroban RPC provider
//! offers a durable stream that survives a reconnect without replay anyway.
//!
//! [`HttpClient`] is the one real implementation: a minimal JSON-RPC 2.0
//! client speaking directly to a Soroban RPC endpoint's `getHealth`,
//! `getEvents`, and `getLatestLedger` methods. It decodes each event's
//! base64 XDR topics and value into the typed [`RawValue`] shapes
//! `ingest::parse` expects, so nothing downstream of this module ever
//! touches base64 or XDR directly.

use anyhow::{anyhow, Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use stellar_xdr::curr::{Limits, ReadXdr, ScAddress, ScVal};

/// A scalar in an event payload, in the shapes the registry actually emits.
///
/// This is deliberately not a general XDR value type: the registry emits a
/// small, fixed set of shapes, and a narrow enum makes a payload-shape change
/// a compile error in `parse.rs` rather than a runtime surprise.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum RawValue {
    Void,
    U32(u32),
    U64(u64),
    I128(i128),
    Bool(bool),
    /// Stellar strkey address.
    Address(String),
    /// Hex-encoded bytes.
    Bytes(String),
    /// Soroban Symbol (stored as a string).
    Symbol(String),
    /// Soroban String payload, decoded as UTF-8.
    String(String),
}

/// One event as the RPC returns it, before typed parsing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RawEvent {
    pub ledger: u32,
    pub ledger_close_time: i64,
    pub tx_hash: String,
    pub event_index: u32,
    /// The `(verb, noun)` topic pair, as symbols.
    pub topics: Vec<String>,
    /// Payload fields, in the order the contract published them.
    pub values: Vec<RawValue>,
}

/// One page of events from a ledger range.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EventPage {
    pub events: Vec<RawEvent>,
    /// Highest ledger this page covers; ingestion checkpoints on it.
    pub latest_ledger_scanned: u32,
    /// Opaque Soroban RPC pagination cursor returned alongside this page, if any.
    pub cursor: Option<String>,
}

/// A source of contract events over a ledger range.
#[allow(async_fn_in_trait)]
pub trait EventSource {
    /// Fetch events for `contract_id` in `[start_ledger, start_ledger + limit)`.
    async fn get_events(
        &self,
        contract_id: &str,
        start_ledger: u32,
        limit: u32,
    ) -> Result<EventPage>;

    /// The current chain tip, so backfill knows when it has caught up.
    async fn latest_ledger(&self) -> Result<u32>;
}

/// A minimal JSON-RPC 2.0 client for the one Soroban RPC endpoint the
/// indexer talks to. Not a general-purpose Soroban SDK client: the indexer
/// never builds or signs a transaction, so it has no need for one.
pub struct HttpClient {
    http: reqwest::Client,
    url: String,
}

impl HttpClient {
    pub fn new(url: &str) -> Self {
        HttpClient {
            // A hung request must fail, not park the whole ingest loop (and
            // with it the health endpoint's picture of the world) forever.
            http: reqwest::Client::builder()
                .timeout(std::time::Duration::from_secs(30))
                .build()
                .expect("static client config"),
            url: url.to_string(),
        }
    }

    async fn call(&self, method: &str, params: Value) -> Result<Value> {
        let body = json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": params });
        let res = self
            .http
            .post(&self.url)
            .json(&body)
            .send()
            .await
            .with_context(|| format!("rpc transport failure calling {method}"))?;
        let status = res.status();
        if !status.is_success() {
            return Err(anyhow!("rpc transport: HTTP {status} calling {method}"));
        }
        let envelope: Value = res
            .json()
            .await
            .with_context(|| format!("rpc response for {method} was not valid JSON"))?;
        if let Some(err) = envelope.get("error") {
            return Err(anyhow!("rpc error calling {method}: {err}"));
        }
        envelope
            .get("result")
            .cloned()
            .ok_or_else(|| anyhow!("rpc response for {method} had no result field"))
    }

    /// Fails if the endpoint does not report itself healthy. Called once at
    /// startup so a misconfigured `INDEXER_RPC_URL` is caught immediately,
    /// not on the first real `getEvents` call deep in the ingest loop.
    pub async fn get_health(&self) -> Result<()> {
        let result = self.call("getHealth", json!({})).await?;
        match result.get("status").and_then(Value::as_str) {
            Some("healthy") => Ok(()),
            other => Err(anyhow!("unhealthy rpc endpoint: {other:?}")),
        }
    }
}

/// The `getEvents` response shape, before XDR decoding.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawEventsPage {
    #[serde(default)]
    events: Vec<RawRpcEvent>,
    latest_ledger: u32,
    #[serde(default)]
    cursor: Option<String>,
}

/// One event exactly as `getEvents` serves it: topics and value are still
/// base64 XDR, and the event's index within its ledger is folded into `id`
/// as a TOID-derived string (`<toid>-<index>`) rather than its own field.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawRpcEvent {
    id: String,
    ledger: u32,
    ledger_closed_at: String,
    tx_hash: String,
    topic: Vec<String>,
    value: String,
}

/// The trailing `-<index>` segment of a TOID-derived event id is the event's
/// position within its ledger. Malformed input maps to `0` rather than
/// failing the whole page: the index is a display/ordering aid, not part of
/// any invariant ingestion depends on.
fn event_index_from_id(id: &str) -> u32 {
    id.rsplit('-')
        .next()
        .and_then(|s| s.parse().ok())
        .unwrap_or(0)
}

fn decode_symbol(b64: &str) -> Result<String> {
    let val = ScVal::from_xdr_base64(b64, Limits::none())
        .with_context(|| format!("topic {b64:?} is not valid XDR"))?;
    match val {
        ScVal::Symbol(sym) => Ok(sym.0.to_string()),
        other => Err(anyhow!("expected a Symbol topic, got {other:?}")),
    }
}

fn decode_address(addr: &ScAddress) -> String {
    // `stellar_strkey`'s encoders are already deterministic and canonical
    // for a given set of raw bytes -- an `ScAddress` (unlike a caller-
    // supplied query string) can never itself be a muxed address, since that
    // XDR type has no muxed variant. Still routed through the shared
    // `normalize_address` (issue 0364's acceptance criterion: one function
    // used by every ingestion and query path, not just the query side where
    // a real ambiguity exists) rather than calling `.to_string()` directly
    // here and only there.
    let raw = match addr {
        ScAddress::Account(account_id) => {
            let stellar_xdr::curr::PublicKey::PublicKeyTypeEd25519(key) = &account_id.0;
            stellar_strkey::ed25519::PublicKey(key.0).to_string()
        }
        ScAddress::Contract(hash) => stellar_strkey::Contract(hash.0).to_string(),
    };
    crate::address::normalize_address(&raw).unwrap_or(raw)
}

fn decode_scval(val: ScVal) -> Result<RawValue> {
    match val {
        ScVal::Void => Ok(RawValue::Void),
        ScVal::U32(v) => Ok(RawValue::U32(v)),
        ScVal::U64(v) => Ok(RawValue::U64(v)),
        ScVal::I128(parts) => {
            let hi = i128::from(parts.hi);
            let lo = i128::from(parts.lo);
            Ok(RawValue::I128((hi << 64) | lo))
        }
        ScVal::Bool(v) => Ok(RawValue::Bool(v)),
        ScVal::Address(addr) => Ok(RawValue::Address(decode_address(&addr))),
        ScVal::Bytes(b) => Ok(RawValue::Bytes(hex::encode(b.0.to_vec()))),
        ScVal::Symbol(sym) => Ok(RawValue::Symbol(sym.0.to_string())),
        ScVal::String(s) => {
            let bytes: Vec<u8> = s.into();
            let text = std::str::from_utf8(&bytes)
                .map_err(|e| anyhow!("ScVal::String payload is not valid UTF-8: {e}"))?;
            Ok(RawValue::String(text.to_string()))
        }
        other => Err(anyhow!(
            "unexpected value shape in event payload: {other:?}"
        )),
    }
}

/// Decodes the base64 `value` field into the flat list of [`RawValue`]s the
/// contract published, per `e.events().publish(topics, (data...))`. The
/// contract always publishes a tuple, which XDR-encodes as `ScVal::Vec`; a
/// single non-tuple value would mean the contract's event shape changed
/// underneath the indexer, so that case is an error, not silently wrapped.
fn decode_values(b64: &str) -> Result<Vec<RawValue>> {
    let val = ScVal::from_xdr_base64(b64, Limits::none())
        .with_context(|| format!("event value {b64:?} is not valid XDR"))?;
    match val {
        ScVal::Vec(Some(vec)) => vec.0.to_vec().into_iter().map(decode_scval).collect(),
        other => Err(anyhow!("expected a Vec of payload fields, got {other:?}")),
    }
}

fn decode_event(raw: RawRpcEvent) -> Result<RawEvent> {
    let topics = raw
        .topic
        .iter()
        .map(|t| decode_symbol(t))
        .collect::<Result<Vec<String>>>()
        .with_context(|| format!("decoding topics for event {}", raw.id))?;
    let values = decode_values(&raw.value)
        .with_context(|| format!("decoding value for event {}", raw.id))?;
    let ledger_close_time = chrono::DateTime::parse_from_rfc3339(&raw.ledger_closed_at)
        .with_context(|| format!("event {} has an unparseable ledgerClosedAt", raw.id))?
        .timestamp();
    Ok(RawEvent {
        ledger: raw.ledger,
        ledger_close_time,
        tx_hash: raw.tx_hash,
        event_index: event_index_from_id(&raw.id),
        topics,
        values,
    })
}

impl EventSource for HttpClient {
    async fn get_events(
        &self,
        contract_id: &str,
        start_ledger: u32,
        limit: u32,
    ) -> Result<EventPage> {
        let mut all_events = Vec::new();
        let mut latest_ledger_scanned = 0u32;
        let mut cursor: Option<String> = None;

        loop {
            let params = match &cursor {
                None => json!({
                    "startLedger": start_ledger,
                    "filters": [{ "type": "contract", "contractIds": [contract_id] }],
                    "pagination": { "limit": limit },
                }),
                Some(cur) => json!({
                    "filters": [{ "type": "contract", "contractIds": [contract_id] }],
                    "pagination": { "cursor": cur, "limit": limit },
                }),
            };
            let result = self.call("getEvents", params).await?;
            let page: RawEventsPage = serde_json::from_value(result)
                .context("getEvents response had an unexpected shape")?;
            let page_len = page.events.len();
            latest_ledger_scanned = latest_ledger_scanned.max(page.latest_ledger);
            for raw in page.events {
                all_events.push(decode_event(raw)?);
            }

            let next_cursor = page.cursor.filter(|c| !c.is_empty());
            if next_cursor.is_none() || page_len < limit as usize || next_cursor == cursor {
                cursor = next_cursor;
                break;
            }
            cursor = next_cursor;
        }

        Ok(EventPage {
            events: all_events,
            latest_ledger_scanned,
            cursor,
        })
    }

    async fn latest_ledger(&self) -> Result<u32> {
        let result = self.call("getLatestLedger", json!({})).await?;
        result
            .get("sequence")
            .and_then(Value::as_u64)
            .map(|n| n as u32)
            .ok_or_else(|| anyhow!("getLatestLedger response had no sequence field"))
    }
}

#[cfg(test)]
pub mod fixture {
    //! An in-memory [`EventSource`] for deterministic tests.

    use super::*;
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    /// A fixed set of events, served by ledger range.
    #[derive(Clone, Default)]
    pub struct FixtureSource {
        events: Vec<RawEvent>,
        tip: u32,
        /// Ledger at which the next `get_events` call fails, simulating an
        /// interrupted backfill.
        fail_at: Arc<Mutex<Option<u32>>>,
        /// Number of `get_events` calls served, for asserting page counts.
        calls: Arc<Mutex<usize>>,
        /// How long the next `get_events` call sleeps before returning,
        /// simulating a pass that is genuinely in flight -- e.g. to test that
        /// a shutdown signal arriving mid-pass waits for it rather than
        /// truncating it.
        delay: Arc<Mutex<Option<Duration>>>,
    }

    impl FixtureSource {
        pub fn new(events: Vec<RawEvent>, tip: u32) -> Self {
            Self {
                events,
                tip,
                fail_at: Arc::new(Mutex::new(None)),
                calls: Arc::new(Mutex::new(0)),
                delay: Arc::new(Mutex::new(None)),
            }
        }

        /// Make the next request covering `ledger` fail once.
        pub fn fail_once_at(&self, ledger: u32) {
            *self.fail_at.lock().expect("fixture lock") = Some(ledger);
        }

        /// Make the next `get_events` call sleep for `delay` before
        /// returning, once.
        pub fn delay_next(&self, delay: Duration) {
            *self.delay.lock().expect("fixture lock") = Some(delay);
        }

        pub fn call_count(&self) -> usize {
            *self.calls.lock().expect("fixture lock")
        }
    }

    impl EventSource for FixtureSource {
        async fn get_events(
            &self,
            _contract_id: &str,
            start_ledger: u32,
            limit: u32,
        ) -> Result<EventPage> {
            *self.calls.lock().expect("fixture lock") += 1;

            let delay = self.delay.lock().expect("fixture lock").take();
            if let Some(delay) = delay {
                tokio::time::sleep(delay).await;
            }

            let end = start_ledger.saturating_add(limit);
            {
                let mut fail_at = self.fail_at.lock().expect("fixture lock");
                if let Some(ledger) = *fail_at {
                    if ledger >= start_ledger && ledger < end {
                        *fail_at = None;
                        anyhow::bail!("simulated RPC failure at ledger {ledger}");
                    }
                }
            }

            let events: Vec<RawEvent> = self
                .events
                .iter()
                .filter(|e| e.ledger >= start_ledger && e.ledger < end)
                .cloned()
                .collect();

            Ok(EventPage {
                events,
                latest_ledger_scanned: end.saturating_sub(1).min(self.tip),
                cursor: None,
            })
        }

        async fn latest_ledger(&self) -> Result<u32> {
            Ok(self.tip)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn event_index_parses_the_toid_suffix() {
        assert_eq!(event_index_from_id("0000019519413221376-0000000042"), 42);
        assert_eq!(event_index_from_id("not-a-toid-3"), 3);
        assert_eq!(event_index_from_id("garbage"), 0);
    }

    #[test]
    fn decode_symbol_rejects_a_non_symbol_value() {
        // XDR for ScVal::U32(1) -- a validly-encoded value of the wrong type.
        let u32_one_b64 = "AAAAAwAAAAE=";
        let err = decode_symbol(u32_one_b64).unwrap_err();
        assert!(err.to_string().contains("Symbol"));
    }

    #[test]
    fn raw_events_page_deserializes_optional_cursor() {
        let with_cursor: RawEventsPage = serde_json::from_value(json!({
            "events": [],
            "latestLedger": 123,
            "cursor": "0000123-0000000001"
        }))
        .unwrap();
        assert_eq!(with_cursor.cursor.as_deref(), Some("0000123-0000000001"));
        assert_eq!(with_cursor.latest_ledger, 123);

        let without_cursor: RawEventsPage = serde_json::from_value(json!({
            "events": [],
            "latestLedger": 456
        }))
        .unwrap();
        assert_eq!(without_cursor.cursor, None);
    }

    #[tokio::test]
    async fn http_client_paginates_get_events_until_cursor_exhausted() {
        use axum::{extract::State, routing::post, Json, Router};
        use std::sync::{Arc, Mutex};
        use stellar_xdr::curr::WriteXdr;
        use tokio::net::TcpListener;

        let captured_params: Arc<Mutex<Vec<Value>>> = Arc::new(Mutex::new(Vec::new()));
        let state = captured_params.clone();

        // Valid base64 XDR for Symbol("reg") and empty ScVal::Vec.
        let sym_b64 = stellar_xdr::curr::ScVal::Symbol(stellar_xdr::curr::ScSymbol(
            "reg".try_into().unwrap(),
        ))
        .to_xdr_base64(Limits::none())
        .unwrap();
        let vec_b64 = stellar_xdr::curr::ScVal::Vec(Some(Default::default()))
            .to_xdr_base64(Limits::none())
            .unwrap();

        let app = Router::new()
            .route(
                "/",
                post(
                    move |State(params_log): State<Arc<Mutex<Vec<Value>>>>,
                          Json(req): Json<Value>| {
                        let sym = sym_b64.clone();
                        let val = vec_b64.clone();
                        async move {
                            let call_idx = {
                                let mut guard = params_log.lock().unwrap();
                                let idx = guard.len();
                                guard.push(req["params"].clone());
                                idx
                            };
                            let result = if call_idx == 0 {
                                json!({
                                    "latestLedger": 10,
                                    "cursor": "cur-1",
                                    "events": [{
                                        "id": "1-1",
                                        "ledger": 10,
                                        "ledgerClosedAt": "2026-01-01T00:00:00Z",
                                        "txHash": "tx1",
                                        "topic": [sym],
                                        "value": val
                                    }]
                                })
                            } else {
                                json!({
                                    "latestLedger": 11,
                                    "events": [{
                                        "id": "2-2",
                                        "ledger": 11,
                                        "ledgerClosedAt": "2026-01-01T00:00:05Z",
                                        "txHash": "tx2",
                                        "topic": [sym],
                                        "value": val
                                    }]
                                })
                            };
                            Json(json!({ "jsonrpc": "2.0", "id": 1, "result": result }))
                        }
                    },
                ),
            )
            .with_state(state);

        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let server = tokio::spawn(async move {
            axum::serve(listener, app).await.unwrap();
        });

        let client = HttpClient::new(&format!("http://{addr}/"));
        let page = client.get_events("CCONTRACT", 10, 1).await.unwrap();
        server.abort();

        assert_eq!(page.events.len(), 2);
        assert_eq!(page.events[0].tx_hash, "tx1");
        assert_eq!(page.events[1].tx_hash, "tx2");
        assert_eq!(page.latest_ledger_scanned, 11);
        assert_eq!(page.cursor, None);

        let params = captured_params.lock().unwrap();
        assert_eq!(params.len(), 2);
        assert_eq!(params[0]["startLedger"], 10);
        assert!(params[1].get("startLedger").is_none());
        assert_eq!(params[1]["pagination"]["cursor"], "cur-1");
        assert_eq!(params[1]["pagination"]["limit"], 1);
    }
}
