//! Startup configuration.
//!
//! Every value is validated at startup and reported together, following the
//! discipline the keeper-bot's `requireEnv` established: a misconfigured
//! service fails immediately with the full list of what is wrong, rather than
//! crashing on first use somewhere deep in the ingest loop.

use std::fmt::Write as _;

/// How log records are rendered.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LogFormat {
    /// The `tracing_subscriber` human-readable format. This is the default.
    #[default]
    Human,
    /// One JSON object per line, for log pipelines.
    Json,
}

impl LogFormat {
    /// Parses `INDEXER_LOG_FORMAT`. Unknown values are reported by the caller
    /// so one restart surfaces every configuration problem at once.
    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "human" | "text" => Some(Self::Human),
            "json" => Some(Self::Json),
            _ => None,
        }
    }
}

/// Everything the indexer needs to run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    /// Soroban RPC endpoint to poll `getEvents` against.
    pub rpc_url: String,
    /// Contract id to filter events on.
    pub contract_id: String,
    /// sqlx connection string for the event store.
    pub database_url: String,
    /// Ledger to begin backfill from on a fresh database.
    ///
    /// The contract's deployment ledger where it is known; on a network where
    /// it is not, any ledger at or before the `initialize` call.
    pub start_ledger: u32,
    /// Address the HTTP/WebSocket API binds to.
    pub bind_address: String,
    /// Seconds between `getEvents` polls once caught up.
    pub poll_interval_secs: u64,
    /// Ledgers requested per `getEvents` page during backfill.
    pub backfill_page_size: u32,
    /// Seconds a cached aggregate response may be served for.
    ///
    /// This is the staleness bound the API promises: no cached response is
    /// ever older than this. `0` disables aggregate caching entirely, for a
    /// deployment that needs read-your-own-writes and will pay for it.
    pub cache_ttl_secs: u64,
    /// Requests a single client (by API key, else by IP) may make per second
    /// against the REST API or new WebSocket connections, sustained.
    pub rate_limit_per_second: u32,
    /// Extra requests a client may burst above `rate_limit_per_second`
    /// before being throttled, refilling at that same per-second rate.
    pub rate_limit_burst: u32,
    /// Browser origins allowed to call the API cross-origin, from
    /// `INDEXER_CORS_ORIGINS` (comma-separated, e.g.
    /// `https://dashboard.example.org`). Empty allows no cross-origin
    /// requests; wildcards are rejected so exposure is always explicit.
    pub allowed_origins: Vec<String>,
    /// Maximum seconds a SIGINT/SIGTERM shutdown waits for an in-flight
    /// ingestion pass to finish and checkpoint before exiting anyway.
    pub shutdown_drain_secs: u64,
    /// Ingestion lag, in ledgers, past which /health reports unhealthy
    /// (issue #359). Roughly 5 minutes at one ledger every ~5 seconds.
    pub max_healthy_lag_ledgers: u32,
    /// Renderer for log records, from `INDEXER_LOG_FORMAT`.
    pub log_format: LogFormat,
    /// OTLP/HTTP endpoint for trace export. Unset means no exporter and no
    /// tracing layer are constructed, so tracing stays inert (issue #729).
    pub otlp_endpoint: Option<String>,
}

/// A configuration value that is missing or unusable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigError {
    /// Every problem found, so one restart surfaces all of them.
    pub problems: Vec<String>,
}

impl std::fmt::Display for ConfigError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "invalid indexer configuration:")?;
        for problem in &self.problems {
            writeln!(f, "  - {problem}")?;
        }
        let mut hint = String::new();
        let _ = write!(
            hint,
            "set these in the environment or a .env file; see indexer/README.md"
        );
        write!(f, "{hint}")
    }
}

impl std::error::Error for ConfigError {}

/// Default seconds between polls once the indexer is caught up.
const DEFAULT_POLL_INTERVAL_SECS: u64 = 5;
/// Default ledgers per page while backfilling.
const DEFAULT_BACKFILL_PAGE_SIZE: u32 = 200;
/// Default API bind address.
const DEFAULT_BIND_ADDRESS: &str = "127.0.0.1:8080";
/// Default sustained requests per second per client — generous enough for
/// normal dashboard polling and keeper-bot usage, bounded against a single
/// client monopolizing capacity. Tune via `INDEXER_RATE_LIMIT_PER_SECOND`
/// once real usage is observed.
const DEFAULT_RATE_LIMIT_PER_SECOND: u32 = 20;
/// Default burst allowance above the sustained rate.
const DEFAULT_RATE_LIMIT_BURST: u32 = 40;
/// Default maximum seconds a shutdown waits for an in-flight pass to drain.
const DEFAULT_SHUTDOWN_DRAIN_SECS: u64 = 30;
const DEFAULT_MAX_HEALTHY_LAG_LEDGERS: u32 = 60;

impl Config {
    /// Read and validate configuration from the process environment.
    pub fn from_env() -> Result<Self, ConfigError> {
        Self::from_source(|key| std::env::var(key).ok())
    }

    /// Read and validate configuration from an arbitrary source.
    ///
    /// Taking the lookup as a closure keeps this testable without mutating
    /// the process environment, which is global state shared by every test in
    /// the binary.
    pub fn from_source(get: impl Fn(&str) -> Option<String>) -> Result<Self, ConfigError> {
        let mut problems = Vec::new();

        let mut required = |key: &str| -> String {
            match get(key) {
                Some(v) if !v.trim().is_empty() => v.trim().to_string(),
                Some(_) => {
                    problems.push(format!("{key} is set but empty"));
                    String::new()
                }
                None => {
                    problems.push(format!("{key} is not set"));
                    String::new()
                }
            }
        };

        let rpc_url = required("INDEXER_RPC_URL");
        let contract_id = required("INDEXER_CONTRACT_ID");
        let database_url = required("INDEXER_DATABASE_URL");
        let start_ledger_raw = required("INDEXER_START_LEDGER");

        // `required` has already reported an absent value; only report a
        // second problem here when a present value cannot be parsed.
        let start_ledger = if start_ledger_raw.is_empty() {
            0
        } else {
            match start_ledger_raw.parse::<u32>() {
                Ok(v) => v,
                Err(_) => {
                    problems.push(format!(
                        "INDEXER_START_LEDGER must be a ledger sequence number, got {start_ledger_raw:?}"
                    ));
                    0
                }
            }
        };

        if !(rpc_url.is_empty()
            || rpc_url.starts_with("http://")
            || rpc_url.starts_with("https://"))
        {
            problems.push(format!(
                "INDEXER_RPC_URL must be an http(s) URL, got {rpc_url:?}"
            ));
        }

        let bind_address = optional_string(&get, "INDEXER_BIND_ADDRESS", DEFAULT_BIND_ADDRESS);

        let log_format = match get("INDEXER_LOG_FORMAT") {
            Some(value) if !value.trim().is_empty() => match LogFormat::parse(&value) {
                Some(format) => format,
                None => {
                    problems.push(format!(
                        "INDEXER_LOG_FORMAT must be human or json, got {value:?}"
                    ));
                    LogFormat::default()
                }
            },
            _ => LogFormat::default(),
        };

        let poll_interval_secs = optional_parsed(
            &get,
            "INDEXER_POLL_INTERVAL_SECS",
            DEFAULT_POLL_INTERVAL_SECS,
            &mut problems,
        );

        let backfill_page_size = optional_parsed(
            &get,
            "INDEXER_BACKFILL_PAGE_SIZE",
            DEFAULT_BACKFILL_PAGE_SIZE,
            &mut problems,
        );

        if backfill_page_size == 0 {
            problems.push("INDEXER_BACKFILL_PAGE_SIZE must be greater than zero".to_string());
        }

        // No lower bound check: zero is meaningful here (caching off), unlike
        // the page size above where zero is simply unusable.
        let cache_ttl_secs = optional_parsed(
            &get,
            "INDEXER_CACHE_TTL_SECS",
            crate::cache::DEFAULT_TTL_SECS,
            &mut problems,
        );

        let rate_limit_per_second = optional_parsed(
            &get,
            "INDEXER_RATE_LIMIT_PER_SECOND",
            DEFAULT_RATE_LIMIT_PER_SECOND,
            &mut problems,
        );

        let rate_limit_burst = optional_parsed(
            &get,
            "INDEXER_RATE_LIMIT_BURST",
            DEFAULT_RATE_LIMIT_BURST,
            &mut problems,
        );

        if rate_limit_per_second == 0 {
            problems.push("INDEXER_RATE_LIMIT_PER_SECOND must be greater than zero".to_string());
        }

        // Off by default: without explicit origins no browser origin is
        // granted CORS headers, so a dashboard must opt in per deployment.
        let allowed_origins = match get("INDEXER_CORS_ORIGINS") {
            Some(value) if !value.trim().is_empty() => parse_cors_origins(&value, &mut problems),
            Some(_) => {
                problems.push("INDEXER_CORS_ORIGINS is set but empty".to_string());
                Vec::new()
            }
            None => Vec::new(),
        };

        let shutdown_drain_secs = optional_parsed(
            &get,
            "INDEXER_SHUTDOWN_DRAIN_SECS",
            DEFAULT_SHUTDOWN_DRAIN_SECS,
            &mut problems,
        );

        let max_healthy_lag_ledgers = optional_parsed(
            &get,
            "INDEXER_MAX_HEALTHY_LAG_LEDGERS",
            DEFAULT_MAX_HEALTHY_LAG_LEDGERS,
            &mut problems,
        );

        if max_healthy_lag_ledgers == 0 {
            // Zero would flag a fully caught-up indexer as unhealthy the
            // moment one new ledger closes - a threshold that can never be
            // satisfied is a misconfiguration, not strictness.
            problems.push("INDEXER_MAX_HEALTHY_LAG_LEDGERS must be greater than zero".to_string());
        }

        // Optional, and off by default. A set-but-blank value is rejected so
        // an operator does not believe export is enabled when it is not.
        let otlp_endpoint = match get("INDEXER_OTLP_ENDPOINT") {
            Some(value) if !value.trim().is_empty() => Some(value.trim().to_string()),
            Some(_) => {
                problems.push("INDEXER_OTLP_ENDPOINT is set but empty".to_string());
                None
            }
            None => None,
        };

        if problems.is_empty() {
            Ok(Self {
                rpc_url,
                contract_id,
                database_url,
                start_ledger,
                bind_address,
                poll_interval_secs,
                backfill_page_size,
                cache_ttl_secs,
                rate_limit_per_second,
                rate_limit_burst,
                allowed_origins,
                shutdown_drain_secs,
                max_healthy_lag_ledgers,
                log_format,
                otlp_endpoint,
            })
        } else {
            Err(ConfigError { problems })
        }
    }
}

/// Parse a comma-separated `INDEXER_CORS_ORIGINS` value into exact origins.
///
/// Each entry must be an `http://` or `https://` origin with no path, query,
/// fragment, credentials, or whitespace. Wildcards are rejected rather than
/// translated, so allowing every origin always requires an explicit list.
fn parse_cors_origins(value: &str, problems: &mut Vec<String>) -> Vec<String> {
    let mut origins = Vec::new();
    for entry in value.split(',') {
        let origin = entry.trim();
        if origin.is_empty() {
            problems.push(format!(
                "INDEXER_CORS_ORIGINS has an empty entry in {value:?}"
            ));
        } else if origin.contains('*') {
            problems.push(format!(
                "INDEXER_CORS_ORIGINS must list explicit origins, got wildcard {origin:?}"
            ));
        } else if !is_origin(origin) {
            problems.push(format!(
                "INDEXER_CORS_ORIGINS entry must be an http(s) origin without a path, got {origin:?}"
            ));
        } else {
            origins.push(origin.to_string());
        }
    }
    origins
}

fn is_origin(value: &str) -> bool {
    let Some(rest) = value
        .strip_prefix("https://")
        .or_else(|| value.strip_prefix("http://"))
    else {
        return false;
    };
    !rest.is_empty()
        && !rest.contains(['/', '?', '#', '@'])
        && !rest.chars().any(char::is_whitespace)
}

fn optional_string(get: &impl Fn(&str) -> Option<String>, key: &str, default: &str) -> String {
    match get(key) {
        Some(v) if !v.trim().is_empty() => v.trim().to_string(),
        _ => default.to_string(),
    }
}

fn optional_parsed<T: std::str::FromStr + Copy>(
    get: &impl Fn(&str) -> Option<String>,
    key: &str,
    default: T,
    problems: &mut Vec<String>,
) -> T {
    match get(key) {
        Some(v) if !v.trim().is_empty() => match v.trim().parse::<T>() {
            Ok(parsed) => parsed,
            Err(_) => {
                problems.push(format!("{key} must be a number, got {v:?}"));
                default
            }
        },
        _ => default,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn source(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> {
        let map: HashMap<String, String> = pairs
            .iter()
            .map(|(k, v)| ((*k).to_string(), (*v).to_string()))
            .collect();
        move |key: &str| map.get(key).cloned()
    }

    fn valid_pairs() -> Vec<(&'static str, &'static str)> {
        vec![
            ("INDEXER_RPC_URL", "https://rpc.example.org"),
            ("INDEXER_CONTRACT_ID", "CCONTRACT"),
            ("INDEXER_DATABASE_URL", "sqlite::memory:"),
            ("INDEXER_START_LEDGER", "1000"),
        ]
    }

    #[test]
    fn accepts_a_complete_configuration_and_applies_defaults() {
        let config = Config::from_source(source(&valid_pairs())).expect("valid config");
        assert_eq!(config.start_ledger, 1000);
        assert_eq!(config.bind_address, DEFAULT_BIND_ADDRESS);
        assert_eq!(config.poll_interval_secs, DEFAULT_POLL_INTERVAL_SECS);
        assert_eq!(config.backfill_page_size, DEFAULT_BACKFILL_PAGE_SIZE);
        assert_eq!(config.cache_ttl_secs, crate::cache::DEFAULT_TTL_SECS);
        assert_eq!(config.rate_limit_per_second, DEFAULT_RATE_LIMIT_PER_SECOND);
        assert_eq!(config.rate_limit_burst, DEFAULT_RATE_LIMIT_BURST);
        assert_eq!(config.shutdown_drain_secs, DEFAULT_SHUTDOWN_DRAIN_SECS);
        assert!(config.allowed_origins.is_empty());
    }

    #[test]
    fn parses_comma_separated_cors_origins() {
        let mut pairs = valid_pairs();
        pairs.push((
            "INDEXER_CORS_ORIGINS",
            " https://dashboard.example.org , http://localhost:3000 ",
        ));
        let config = Config::from_source(source(&pairs)).expect("valid cors origins");
        assert_eq!(
            config.allowed_origins,
            vec![
                "https://dashboard.example.org".to_string(),
                "http://localhost:3000".to_string()
            ]
        );
    }

    #[test]
    fn rejects_a_wildcard_cors_origin() {
        let mut pairs = valid_pairs();
        pairs.push(("INDEXER_CORS_ORIGINS", "*"));
        let err = Config::from_source(source(&pairs)).expect_err("wildcard origin");
        assert_eq!(err.problems.len(), 1);
        assert!(err.problems[0].contains("wildcard"));
    }

    #[test]
    fn rejects_cors_origins_with_a_path_or_non_http_scheme() {
        let mut pairs = valid_pairs();
        pairs.push((
            "INDEXER_CORS_ORIGINS",
            "https://dashboard.example.org/app,ws://rpc.example.org",
        ));
        let err = Config::from_source(source(&pairs)).expect_err("malformed origins");
        assert_eq!(err.problems.len(), 2);
        assert!(err
            .problems
            .iter()
            .all(|problem| problem.contains("INDEXER_CORS_ORIGINS")));
    }

    #[test]
    fn rejects_a_blank_cors_origins_value() {
        let mut pairs = valid_pairs();
        pairs.push(("INDEXER_CORS_ORIGINS", "   "));
        let err = Config::from_source(source(&pairs)).expect_err("blank cors origins");
        assert_eq!(err.problems.len(), 1);
        assert!(err.problems[0].contains("INDEXER_CORS_ORIGINS is set but empty"));
    }

    #[test]
    fn reports_every_missing_value_at_once() {
        let err = Config::from_source(source(&[])).expect_err("nothing is set");
        // All four required keys, not just the first one encountered.
        assert_eq!(err.problems.len(), 4);
        let rendered = err.to_string();
        for key in [
            "INDEXER_RPC_URL",
            "INDEXER_CONTRACT_ID",
            "INDEXER_DATABASE_URL",
            "INDEXER_START_LEDGER",
        ] {
            assert!(rendered.contains(key), "{rendered} should mention {key}");
        }
    }

    #[test]
    fn rejects_an_empty_value_as_loudly_as_a_missing_one() {
        let mut pairs = valid_pairs();
        pairs[1].1 = "   ";
        let err = Config::from_source(source(&pairs)).expect_err("blank contract id");
        assert!(err
            .to_string()
            .contains("INDEXER_CONTRACT_ID is set but empty"));
    }

    #[test]
    fn rejects_an_unparseable_start_ledger_without_double_reporting() {
        let mut pairs = valid_pairs();
        pairs[3].1 = "genesis";
        let err = Config::from_source(source(&pairs)).expect_err("bad start ledger");
        assert_eq!(err.problems.len(), 1);
        assert!(err.problems[0].contains("INDEXER_START_LEDGER"));
    }

    #[test]
    fn rejects_a_non_http_rpc_url() {
        let mut pairs = valid_pairs();
        pairs[0].1 = "ws://rpc.example.org";
        let err = Config::from_source(source(&pairs)).expect_err("non-http rpc url");
        assert!(err.problems[0].contains("INDEXER_RPC_URL"));
    }

    #[test]
    fn rejects_a_zero_backfill_page_size() {
        let mut pairs = valid_pairs();
        pairs.push(("INDEXER_BACKFILL_PAGE_SIZE", "0"));
        let err = Config::from_source(source(&pairs)).expect_err("zero page size");
        assert!(err.problems[0].contains("INDEXER_BACKFILL_PAGE_SIZE"));
    }

    #[test]
    fn defaults_to_human_log_output_and_accepts_json() {
        let config = Config::from_source(source(&valid_pairs())).expect("valid config");
        assert_eq!(config.log_format, LogFormat::Human);

        let mut pairs = valid_pairs();
        pairs.push(("INDEXER_LOG_FORMAT", "JSON"));
        let config = Config::from_source(source(&pairs)).expect("json log format");
        assert_eq!(config.log_format, LogFormat::Json);
    }

    #[test]
    fn rejects_an_unknown_log_format() {
        let mut pairs = valid_pairs();
        pairs.push(("INDEXER_LOG_FORMAT", "xml"));
        let err = Config::from_source(source(&pairs)).expect_err("unknown log format");
        assert_eq!(err.problems.len(), 1);
        assert!(err.problems[0].contains("INDEXER_LOG_FORMAT"));
    }

    #[test]
    fn otlp_endpoint_defaults_to_none_when_unset() {
        let config = Config::from_source(source(&valid_pairs())).expect("valid config");
        assert_eq!(config.otlp_endpoint, None);
    }

    #[test]
    fn otlp_endpoint_is_read_when_set() {
        let mut pairs = valid_pairs();
        pairs.push(("INDEXER_OTLP_ENDPOINT", "http://collector.example.org:4318"));
        let config = Config::from_source(source(&pairs)).expect("valid config");
        assert_eq!(
            config.otlp_endpoint.as_deref(),
            Some("http://collector.example.org:4318")
        );
    }

    #[test]
    fn rejects_a_blank_otlp_endpoint() {
        let mut pairs = valid_pairs();
        pairs.push(("INDEXER_OTLP_ENDPOINT", "   "));
        let err = Config::from_source(source(&pairs)).expect_err("blank otlp endpoint");
        assert_eq!(err.problems.len(), 1);
        assert!(err.problems[0].contains("INDEXER_OTLP_ENDPOINT"));
    }
}
