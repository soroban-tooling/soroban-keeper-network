//! REST handlers.
//!
//! Every route answers one of the query shapes the design document identified
//! as a real consumer need: a task with its history, tasks by owner, tasks by
//! keeper, the current admin config, and a paginated event feed.

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use serde::Deserialize;

use super::types::{
    AdminConfigResponse, ApiError, EventFeedResponse, FeedTasksResponse, HealthResponse,
    TaskDetail, TaskListResponse,
};
use super::ApiState;
use crate::address::normalize_address;
use crate::cache::LeaderboardKey;
use crate::events::EventType;
use crate::queries::leaderboard::{leaderboard, Leaderboard, RankBy};

/// Default events per page when the caller does not say.
const DEFAULT_PAGE_SIZE: u32 = 50;
/// Largest page a caller may request, so one request cannot pull the feed.
const MAX_PAGE_SIZE: u32 = 500;

/// Default tasks per page.
pub const DEFAULT_TASK_PAGE_SIZE: u32 = 50;
/// Maximum tasks allowed per page request.
pub const MAX_TASK_PAGE_SIZE: u32 = 200;

/// Default history events returned for a single task.
pub const DEFAULT_TASK_HISTORY_LIMIT: u32 = 50;
/// Maximum history events returned for a single task.
pub const MAX_TASK_HISTORY_LIMIT: u32 = 200;

/// Alignment for public leaderboard time windows (60 seconds).
pub const LEADERBOARD_WINDOW_ALIGNMENT_SECS: i64 = 60;

/// Query parameters for task lists by owner or keeper.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct TaskListQuery {
    /// Cursor from a previous response's `next_cursor`.
    pub after: Option<u64>,
    /// Tasks per page (default 50, max 200).
    pub limit: Option<u32>,
}

/// Query parameters for task detail history.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct TaskQuery {
    /// Maximum history events to return (default 50, max 200).
    pub limit: Option<u32>,
}

/// Every v1 route.
pub fn routes() -> Router<ApiState> {
    Router::new()
        .route("/health", get(health))
        .route("/tasks/{task_id}", get(get_task))
        .route("/owners/{owner}/tasks", get(tasks_by_owner))
        .route("/keepers/{keeper}/tasks", get(tasks_by_keeper))
        .route("/admin/config", get(admin_config))
        .route("/feeds/open-tasks", get(open_tasks_by_feed))
        .route("/leaderboard", get(keeper_leaderboard))
        .route("/events", get(event_feed))
}

/// An error with the status it should be reported as.
///
/// Public because the handlers returning it are public for the OpenAPI
/// derivation; callers construct errors through the helpers below.
pub struct Failure(StatusCode, ApiError);

impl IntoResponse for Failure {
    fn into_response(self) -> Response {
        (self.0, Json(self.1)).into_response()
    }
}

/// Map an internal error to a 500 without leaking its detail to the caller.
fn internal(err: anyhow::Error) -> Failure {
    tracing::error!(error = %err, "request failed");
    Failure(
        StatusCode::INTERNAL_SERVER_ERROR,
        ApiError::new("internal_error", "the request could not be completed"),
    )
}

fn not_found(what: &str) -> Failure {
    Failure(StatusCode::NOT_FOUND, ApiError::new("not_found", what))
}

/// Service liveness and ingestion progress.
#[utoipa::path(
    get,
    path = "/health",
    tag = "indexer",
    responses((status = 200, description = "Service is running", body = HealthResponse))
)]
pub async fn health(State(state): State<ApiState>) -> Result<Json<HealthResponse>, Failure> {
    let checkpoint = state
        .ingestor
        .store()
        .checkpoint()
        .await
        .map_err(internal)?;

    // Lag comes from the in-process progress handle, not another database
    // read: the point of the metric is to keep answering (and to answer
    // honestly) precisely when ingestion - and its database writes - stall.
    let progress = state.progress.snapshot();
    let lag = progress.lag_ledgers();
    // Unknown lag is not unhealthy on its own: before the first ingestion
    // cycle there is nothing to measure. A *stalled* loop still flips this,
    // because the tip observation keeps advancing while ingestion does not.
    let healthy = lag.is_none_or(|l| l <= state.max_healthy_lag_ledgers);

    Ok(Json(HealthResponse {
        status: if healthy { "ok" } else { "lagging" }.to_string(),
        last_ingested_ledger: checkpoint.map(|c| c.last_ledger),
        backfill_complete: checkpoint.is_some_and(|c| c.backfill_complete),
        latest_known_ledger: progress.latest_known_ledger,
        ingestion_lag_ledgers: lag,
        max_healthy_lag_ledgers: state.max_healthy_lag_ledgers,
        healthy,
    }))
}

/// One task, with its observed history bounded by limit.
#[utoipa::path(
    get,
    path = "/tasks/{task_id}",
    tag = "indexer",
    params(
        ("task_id" = u64, Path, description = "Task id"),
        ("limit" = Option<u32>, Query, description = "Maximum history events to return (default 50, max 200)")
    ),
    responses(
        (status = 200, description = "Task state and history", body = TaskDetail),
        (status = 404, description = "No such task has been indexed", body = ApiError)
    )
)]
pub async fn get_task(
    State(state): State<ApiState>,
    Path(task_id): Path<u64>,
    Query(query): Query<TaskQuery>,
) -> Result<Json<TaskDetail>, Failure> {
    let store = state.ingestor.store();
    let task = store
        .task_state(task_id)
        .await
        .map_err(internal)?
        .ok_or_else(|| not_found("no task with that id has been indexed"))?;

    let limit = query
        .limit
        .unwrap_or(DEFAULT_TASK_HISTORY_LIMIT)
        .clamp(1, MAX_TASK_HISTORY_LIMIT);
    let history = store
        .task_history_bounded(task_id, limit)
        .await
        .map_err(internal)?;

    Ok(Json(TaskDetail { task, history }))
}

/// Tasks registered by an owner, paginated and capped.
#[utoipa::path(
    get,
    path = "/owners/{owner}/tasks",
    tag = "indexer",
    params(
        ("owner" = String, Path, description = "Owner address"),
        ("after" = Option<u64>, Query, description = "Cursor from a previous response's next_cursor"),
        ("limit" = Option<u32>, Query, description = "Tasks per page (default 50, max 200)")
    ),
    responses((status = 200, description = "Tasks for the owner", body = TaskListResponse))
)]
pub async fn tasks_by_owner(
    State(state): State<ApiState>,
    Path(owner): Path<String>,
    Query(query): Query<TaskListQuery>,
) -> Result<Json<TaskListResponse>, Failure> {
    let owner = normalize_address(&owner).unwrap_or(owner);
    let limit = query
        .limit
        .unwrap_or(DEFAULT_TASK_PAGE_SIZE)
        .clamp(1, MAX_TASK_PAGE_SIZE);

    let store = state.ingestor.store();
    let (ids, next_cursor) = store
        .task_ids_by_owner_paged(&owner, query.after, limit)
        .await
        .map_err(internal)?;
    let tasks = store.task_states(&ids).await.map_err(internal)?;

    Ok(Json(TaskListResponse {
        address: owner,
        tasks,
        next_cursor,
    }))
}

/// Tasks a keeper has claimed or executed, paginated and capped.
#[utoipa::path(
    get,
    path = "/keepers/{keeper}/tasks",
    tag = "indexer",
    params(
        ("keeper" = String, Path, description = "Keeper address"),
        ("after" = Option<u64>, Query, description = "Cursor from a previous response's next_cursor"),
        ("limit" = Option<u32>, Query, description = "Tasks per page (default 50, max 200)")
    ),
    responses((status = 200, description = "Tasks for the keeper", body = TaskListResponse))
)]
pub async fn tasks_by_keeper(
    State(state): State<ApiState>,
    Path(keeper): Path<String>,
    Query(query): Query<TaskListQuery>,
) -> Result<Json<TaskListResponse>, Failure> {
    let keeper = normalize_address(&keeper).unwrap_or(keeper);
    let limit = query
        .limit
        .unwrap_or(DEFAULT_TASK_PAGE_SIZE)
        .clamp(1, MAX_TASK_PAGE_SIZE);

    let store = state.ingestor.store();
    let (ids, next_cursor) = store
        .task_ids_by_keeper_paged(&keeper, query.after, limit)
        .await
        .map_err(internal)?;
    let tasks = store.task_states(&ids).await.map_err(internal)?;

    Ok(Json(TaskListResponse {
        address: keeper,
        tasks,
        next_cursor,
    }))
}

/// Current registry configuration.
#[utoipa::path(
    get,
    path = "/admin/config",
    tag = "indexer",
    responses((status = 200, description = "Current configuration", body = AdminConfigResponse))
)]
pub async fn admin_config(
    State(state): State<ApiState>,
) -> Result<Json<AdminConfigResponse>, Failure> {
    let config = state
        .ingestor
        .store()
        .admin_config()
        .await
        .map_err(internal)?;
    Ok(Json(config))
}

/// Open tasks grouped by oracle feed.
#[utoipa::path(
    get,
    path = "/feeds/open-tasks",
    tag = "indexer",
    responses((status = 200, description = "Open tasks grouped by oracle feed", body = Vec<FeedTasksResponse>))
)]
pub async fn open_tasks_by_feed(
    State(state): State<ApiState>,
) -> Result<Json<Vec<super::types::FeedTasksResponse>>, Failure> {
    let store = state.ingestor.store();
    let feed_data = store.open_tasks_by_feed().await.map_err(internal)?;

    let mut result = Vec::new();
    for (oracle, asset, threshold, tasks) in feed_data {
        let mut task_list = Vec::new();
        for (task_id, owner, reward) in tasks {
            task_list.push(super::types::TaskByFeed {
                task_id,
                owner,
                status: "open".to_string(),
                reward: crate::events::I128(reward),
            });
        }
        result.push(super::types::FeedTasksResponse {
            feed: format!("{}:{}", oracle, asset),
            threshold: crate::events::I128(threshold),
            tasks: task_list,
        });
    }

    Ok(Json(result))
}

/// Default entries returned by the leaderboard.
const DEFAULT_LEADERBOARD_SIZE: u32 = 25;
/// Largest leaderboard a caller may request.
const MAX_LEADERBOARD_SIZE: u32 = 200;

/// Query parameters for the leaderboard.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct LeaderboardQuery {
    /// `executions` (default), `reward`, or `reputation`.
    pub rank_by: Option<String>,
    /// Only count executions at or after this Unix timestamp; omit for all time.
    /// Values are normalized to 60s windows to prevent arbitrary cache misses.
    pub since: Option<i64>,
    /// Entries to return, capped at 200.
    pub limit: Option<u32>,
}

/// Keepers ranked by executions or by total net reward.
///
/// Ties are broken deterministically: by the other metric, then by keeper
/// address ascending. See `queries::leaderboard` for the full rule.
#[utoipa::path(
    get,
    path = "/leaderboard",
    tag = "indexer",
    params(
        ("rank_by" = Option<String>, Query, description = "executions (default) or reward"),
        ("since" = Option<i64>, Query, description = "Unix timestamp, normalized to 60s windows; omit for all time"),
        ("limit" = Option<u32>, Query, description = "Entries to return (default 25, max 200)")
    ),
    responses(
        (status = 200, description = "Ranked keepers", body = Leaderboard),
        (status = 400, description = "Unknown ranking metric", body = ApiError)
    )
)]
pub async fn keeper_leaderboard(
    State(state): State<ApiState>,
    Query(query): Query<LeaderboardQuery>,
) -> Result<Json<Leaderboard>, Failure> {
    let rank_by = match query.rank_by.as_deref() {
        None => RankBy::Executions,
        Some(name) => RankBy::parse(name).ok_or_else(|| {
            Failure(
                StatusCode::BAD_REQUEST,
                ApiError::new(
                    "unknown_rank_by",
                    format!("no such ranking metric: {name}; expected executions or reward"),
                ),
            )
        })?,
    };

    let limit = query
        .limit
        .unwrap_or(DEFAULT_LEADERBOARD_SIZE)
        .clamp(1, MAX_LEADERBOARD_SIZE);

    // Reject negative timestamps rather than silently normalizing them to 0,
    // and align valid `since` values to 60-second windows so high-cardinality
    // timestamps share a cache entry.
    let since = match query.since {
        Some(s) if s < 0 => {
            return Err(Failure(
                StatusCode::BAD_REQUEST,
                ApiError::new(
                    "invalid_since",
                    format!("since timestamp must be non-negative, got {s}"),
                ),
            ));
        }
        Some(0) => Some(0),
        Some(s) => {
            Some((s / LEADERBOARD_WINDOW_ALIGNMENT_SECS) * LEADERBOARD_WINDOW_ALIGNMENT_SECS)
        }
        None => None,
    };

    let key = LeaderboardKey {
        rank_by,
        since,
        limit,
    };
    let store = state.ingestor.store();
    let board = state
        .caches
        .leaderboard
        .get_or_insert_with(key, || leaderboard(store, rank_by, since, limit))
        .await
        .map_err(internal)?;

    Ok(Json(board))
}

/// Query parameters for the event feed.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct FeedQuery {
    /// Cursor from a previous response's `next_cursor`.
    pub after: Option<i64>,
    /// Events per page, capped at 500.
    pub limit: Option<u32>,
    /// Restrict to one event type, by its wire name.
    pub event_type: Option<String>,
    /// Restrict to events mentioning this address, as owner or keeper.
    pub address: Option<String>,
}

/// A page of ingested events, oldest first.
#[utoipa::path(
    get,
    path = "/events",
    tag = "indexer",
    params(
        ("after" = Option<i64>, Query, description = "Cursor from a previous response"),
        ("limit" = Option<u32>, Query, description = "Events per page (default 50, max 500)"),
        ("event_type" = Option<String>, Query, description = "Filter by event type"),
        ("address" = Option<String>, Query, description = "Filter by owner or keeper address")
    ),
    responses(
        (status = 200, description = "A page of events", body = EventFeedResponse),
        (status = 400, description = "Unknown event type", body = ApiError)
    )
)]
pub async fn event_feed(
    State(state): State<ApiState>,
    Query(query): Query<FeedQuery>,
) -> Result<Json<EventFeedResponse>, Failure> {
    let event_type = match query.event_type.as_deref() {
        Some(name) => Some(EventType::parse(name).ok_or_else(|| {
            Failure(
                StatusCode::BAD_REQUEST,
                ApiError::new("unknown_event_type", format!("no such event type: {name}")),
            )
        })?),
        None => None,
    };

    let limit = query
        .limit
        .unwrap_or(DEFAULT_PAGE_SIZE)
        .clamp(1, MAX_PAGE_SIZE);

    let page = state
        .ingestor
        .store()
        .events_after(query.after, limit, event_type, query.address.as_deref())
        .await
        .map_err(internal)?;

    Ok(Json(EventFeedResponse {
        events: page.events,
        next_cursor: page.next_cursor,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::{router, ApiState};
    use crate::cache::AggregateCaches;
    use crate::events::{EventPayload, I128};
    use crate::ingest::Ingestor;
    use crate::store::Store;
    use axum::body::Body;
    use axum::http::Request;
    // `oneshot` comes from tower's Service extension trait.
    use tower::ServiceExt as _;

    async fn app_with_events() -> axum::Router {
        let store = Store::connect("sqlite::memory:").await.expect("store");

        let events = [
            EventPayload::Initialized {
                admin: "GADMIN".into(),
                reward_token: "GTOKEN".into(),
                fee_bps: 100,
            },
            EventPayload::TaskRegistered {
                task_id: 1,
                owner: "GOWNER".into(),
                reward: I128(1_000),
                deadline: 9_000,
                condition: Some("CCONDITION".into()),
            },
            EventPayload::ConditionNotMet {
                task_id: 1,
                condition: "CCONDITION".into(),
            },
            EventPayload::TaskClaimed {
                task_id: 1,
                keeper: "GKEEPER".into(),
                claim_ledger: 150,
            },
            EventPayload::TaskExecuted {
                task_id: 1,
                keeper: "GKEEPER".into(),
                net_reward: I128(990),
                proof: "proof".into(),
            },
        ];

        for (i, payload) in events.iter().enumerate() {
            store
                .insert_event(100 + i as u32, 500, &format!("tx{i}"), 0, payload)
                .await
                .expect("insert");
        }

        app_watching(store, crate::progress::IngestionProgress::new(), 60)
    }

    fn app_watching(
        store: Store,
        progress: crate::progress::IngestionProgress,
        max_healthy_lag_ledgers: u32,
    ) -> axum::Router {
        router(
            ApiState::new(
                Ingestor::new(store),
                AggregateCaches::from_secs(crate::cache::DEFAULT_TTL_SECS),
                progress,
                max_healthy_lag_ledgers,
            ),
            1_000,
            1_000,
            &[],
        )
    }

    async fn get_json(app: &axum::Router, uri: &str) -> (StatusCode, serde_json::Value) {
        let response = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri(uri)
                    .body(Body::empty())
                    .expect("request"),
            )
            .await
            .expect("response");

        let status = response.status();
        let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("body");
        let json = if bytes.is_empty() {
            serde_json::Value::Null
        } else {
            serde_json::from_slice(&bytes).expect("json body")
        };
        (status, json)
    }

    #[tokio::test]
    async fn health_reports_lag_and_stays_healthy_within_the_threshold() {
        let store = Store::connect("sqlite::memory:").await.expect("store");
        let progress = crate::progress::IngestionProgress::new();
        progress.observe_tip(200);
        progress.observe_ingested(190);
        let app = app_watching(store, progress, 50);

        let (status, body) = get_json(&app, "/v1/health").await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["ingestion_lag_ledgers"], 10);
        assert_eq!(body["latest_known_ledger"], 200);
        assert_eq!(body["max_healthy_lag_ledgers"], 50);
        assert_eq!(body["healthy"], true);
        assert_eq!(body["status"], "ok");
    }

    #[tokio::test]
    async fn health_flips_to_unhealthy_when_a_stall_pushes_lag_past_the_threshold() {
        // Issue #359 acceptance: the stalled-loop simulation. Ingestion
        // freezes at 100 while the observed tip keeps advancing; the same
        // /health that said healthy must say unhealthy once the threshold
        // is crossed - a stalled indexer must not look like a quiet one.
        let store = Store::connect("sqlite::memory:").await.expect("store");
        let progress = crate::progress::IngestionProgress::new();
        progress.observe_tip(100);
        progress.observe_ingested(100);
        let app = app_watching(store, progress.clone(), 50);

        let (_, body) = get_json(&app, "/v1/health").await;
        assert_eq!(body["healthy"], true);

        // The stall: three more cycles observe the tip, none ingest.
        for tip in [120, 145, 151] {
            progress.observe_tip(tip);
        }
        let (status, body) = get_json(&app, "/v1/health").await;
        assert_eq!(
            status,
            StatusCode::OK,
            "unhealthy is a report, not an error status"
        );
        assert_eq!(body["ingestion_lag_ledgers"], 51);
        assert_eq!(body["healthy"], false);
        assert_eq!(body["status"], "lagging");
    }

    #[tokio::test]
    async fn health_before_the_first_cycle_reports_unknown_lag_not_unhealthy() {
        let store = Store::connect("sqlite::memory:").await.expect("store");
        let app = app_watching(store, crate::progress::IngestionProgress::new(), 50);

        let (_, body) = get_json(&app, "/v1/health").await;
        assert_eq!(body["ingestion_lag_ledgers"], serde_json::Value::Null);
        assert_eq!(body["healthy"], true);
    }

    #[tokio::test]
    async fn routes_are_served_under_the_v1_prefix() {
        let app = app_with_events().await;

        let (status, _) = get_json(&app, "/v1/health").await;
        assert_eq!(status, StatusCode::OK);

        // Unversioned paths are not served: the prefix is part of the contract
        // from the first release, not something added later.
        let (status, _) = get_json(&app, "/health").await;
        assert_eq!(status, StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn a_task_is_returned_with_its_full_history() {
        let app = app_with_events().await;
        let (status, body) = get_json(&app, "/v1/tasks/1").await;

        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["task"]["status"], "executed");
        // Reward is a string so large values survive a browser's JSON parse.
        assert_eq!(body["task"]["reward"], "1000");
        assert_eq!(body["task"]["net_reward"], "990");
        assert_eq!(body["task"]["condition"], "CCONDITION");
        assert_eq!(body["task"]["condition_rejection_count"], 1);
        assert_eq!(body["history"].as_array().expect("history").len(), 4);
    }

    #[tokio::test]
    async fn an_unindexed_task_is_a_404_not_an_empty_task() {
        let app = app_with_events().await;
        let (status, body) = get_json(&app, "/v1/tasks/999").await;

        assert_eq!(status, StatusCode::NOT_FOUND);
        assert_eq!(body["error"], "not_found");
    }

    #[tokio::test]
    async fn tasks_are_queryable_by_owner_and_by_keeper() {
        let app = app_with_events().await;

        let (status, body) = get_json(&app, "/v1/owners/GOWNER/tasks").await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["tasks"].as_array().expect("tasks").len(), 1);

        let (status, body) = get_json(&app, "/v1/keepers/GKEEPER/tasks").await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["tasks"].as_array().expect("tasks").len(), 1);

        // An address with no activity gets an empty list, not an error.
        let (status, body) = get_json(&app, "/v1/owners/GNOBODY/tasks").await;
        assert_eq!(status, StatusCode::OK);
        assert!(body["tasks"].as_array().expect("tasks").is_empty());
    }

    #[tokio::test]
    async fn the_admin_config_reflects_the_ingested_events() {
        let app = app_with_events().await;
        let (status, body) = get_json(&app, "/v1/admin/config").await;

        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["admin"], "GADMIN");
        assert_eq!(body["fee_bps"], 100);
    }

    #[tokio::test]
    async fn the_feed_pages_by_cursor_without_repeating_events() {
        let app = app_with_events().await;

        let (status, first) = get_json(&app, "/v1/events?limit=2").await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(first["events"].as_array().expect("events").len(), 2);

        let cursor = first["next_cursor"].as_i64().expect("more pages");
        let (_, second) = get_json(&app, &format!("/v1/events?limit=2&after={cursor}")).await;

        let first_cursors: Vec<i64> = first["events"]
            .as_array()
            .expect("events")
            .iter()
            .map(|e| e["cursor"].as_i64().expect("cursor"))
            .collect();
        for event in second["events"].as_array().expect("events") {
            let cursor = event["cursor"].as_i64().expect("cursor");
            assert!(!first_cursors.contains(&cursor), "no event served twice");
        }
    }

    #[tokio::test]
    async fn the_last_page_reports_no_further_cursor() {
        let app = app_with_events().await;
        let (_, body) = get_json(&app, "/v1/events?limit=100").await;

        assert_eq!(body["events"].as_array().expect("events").len(), 5);
        assert!(body["next_cursor"].is_null(), "end of feed");
    }

    #[tokio::test]
    async fn the_feed_filters_by_event_type_and_address() {
        let app = app_with_events().await;

        let (_, body) = get_json(&app, "/v1/events?event_type=task_executed").await;
        assert_eq!(body["events"].as_array().expect("events").len(), 1);

        let (_, body) = get_json(&app, "/v1/events?address=GKEEPER").await;
        assert_eq!(body["events"].as_array().expect("events").len(), 2);
    }

    #[tokio::test]
    async fn an_unknown_event_type_is_rejected_rather_than_ignored() {
        let app = app_with_events().await;
        let (status, body) = get_json(&app, "/v1/events?event_type=not_an_event").await;

        // Silently returning an unfiltered feed would look like "no such
        // events exist" to a client with a typo in its filter.
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(body["error"], "unknown_event_type");
    }

    #[tokio::test]
    async fn the_leaderboard_is_served_and_ranks_by_executions_by_default() {
        let app = app_with_events().await;
        let (status, body) = get_json(&app, "/v1/leaderboard").await;

        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["rank_by"], "executions");
        let entries = body["entries"].as_array().expect("entries");
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0]["keeper"], "GKEEPER");
        assert_eq!(entries[0]["rank"], 1);
        assert_eq!(entries[0]["total_reward"], "990");
    }

    #[tokio::test]
    async fn the_leaderboard_accepts_a_window_and_a_reward_ranking() {
        let app = app_with_events().await;

        let (status, body) = get_json(&app, "/v1/leaderboard?rank_by=reward").await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["rank_by"], "reward");

        // The fixture's execution closes at 500, so a later window excludes it.
        // `since` is normalized to a 60-second window boundary (100000 -> 99960).
        let (_, body) = get_json(&app, "/v1/leaderboard?since=100000").await;
        assert!(body["entries"].as_array().expect("entries").is_empty());
        assert_eq!(body["since"], 99960);
    }

    #[tokio::test]
    async fn an_unknown_ranking_metric_is_rejected() {
        let app = app_with_events().await;
        let (status, body) = get_json(&app, "/v1/leaderboard?rank_by=popularity").await;

        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(body["error"], "unknown_rank_by");
    }

    #[tokio::test]
    async fn an_oversized_page_request_is_capped_not_rejected() {
        let app = app_with_events().await;
        let (status, _) = get_json(&app, "/v1/events?limit=100000").await;
        assert_eq!(status, StatusCode::OK);
    }

    async fn app_with_multiple_tasks() -> axum::Router {
        let store = Store::connect("sqlite::memory:").await.expect("store");
        for task_id in 1..=4 {
            let payload = EventPayload::TaskRegistered {
                task_id,
                owner: "GOWNER".into(),
                reward: I128(1_000),
                deadline: 9_000,
                condition: None,
            };
            store
                .insert_event(
                    100 + task_id as u32,
                    500,
                    &format!("tx_reg_{task_id}"),
                    0,
                    &payload,
                )
                .await
                .expect("insert");
            let claim = EventPayload::TaskClaimed {
                task_id,
                keeper: "GKEEPER".into(),
                claim_ledger: 150,
            };
            store
                .insert_event(
                    200 + task_id as u32,
                    501,
                    &format!("tx_claim_{task_id}"),
                    0,
                    &claim,
                )
                .await
                .expect("insert");
        }
        app_watching(store, crate::progress::IngestionProgress::new(), 60)
    }

    #[tokio::test]
    async fn task_lists_support_pagination_and_cursor_continuation() {
        let app = app_with_multiple_tasks().await;

        let (status, page1) = get_json(&app, "/v1/owners/GOWNER/tasks?limit=2").await;
        assert_eq!(status, StatusCode::OK);
        let tasks1 = page1["tasks"].as_array().expect("tasks");
        assert_eq!(tasks1.len(), 2);
        assert_eq!(tasks1[0]["task_id"], 4);
        assert_eq!(tasks1[1]["task_id"], 3);
        let cursor = page1["next_cursor"].as_u64().expect("next_cursor");
        assert_eq!(cursor, 3);

        let (status, page2) = get_json(
            &app,
            &format!("/v1/owners/GOWNER/tasks?limit=2&after={cursor}"),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let tasks2 = page2["tasks"].as_array().expect("tasks");
        assert_eq!(tasks2.len(), 2);
        assert_eq!(tasks2[0]["task_id"], 2);
        assert_eq!(tasks2[1]["task_id"], 1);
        assert!(page2["next_cursor"].is_null(), "end of list");
    }

    #[tokio::test]
    async fn task_list_requests_above_the_limit_are_capped() {
        let app = app_with_multiple_tasks().await;
        let (status, body) = get_json(&app, "/v1/owners/GOWNER/tasks?limit=99999").await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["tasks"].as_array().expect("tasks").len(), 4);
    }

    #[tokio::test]
    async fn task_detail_bounds_history_without_corrupting_folded_state() {
        let app = app_with_events().await;

        // Task 1 has 3 events (Registered, Claimed, Executed).
        // Asking for limit=1 bounds history to 1 event, but state remains Executed.
        let (status, body) = get_json(&app, "/v1/tasks/1?limit=1").await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["task"]["status"], "executed");
        assert_eq!(body["task"]["net_reward"], "990");
        assert_eq!(body["history"].as_array().expect("history").len(), 1);
    }

    #[tokio::test]
    async fn leaderboard_normalizes_since_to_shared_sixty_second_window() {
        let app = app_with_events().await;

        let (s1, b1) = get_json(&app, "/v1/leaderboard?since=100010").await;
        assert_eq!(s1, StatusCode::OK);
        assert_eq!(b1["since"], 99960);

        let (s2, b2) = get_json(&app, "/v1/leaderboard?since=100019").await;
        assert_eq!(s2, StatusCode::OK);
        assert_eq!(b2["since"], 99960);
    }

    #[tokio::test]
    async fn leaderboard_rejects_negative_since_and_clamps_extreme_limit() {
        let app = app_with_events().await;

        let (status, body) = get_json(&app, "/v1/leaderboard?since=-1").await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(body["error"], "invalid_since");

        let (status, body) = get_json(&app, "/v1/leaderboard?limit=999999").await;
        assert_eq!(status, StatusCode::OK);
        assert!(body["entries"].as_array().unwrap().len() <= MAX_LEADERBOARD_SIZE as usize);
    }
}
