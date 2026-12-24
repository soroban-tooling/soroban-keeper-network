//! Operator CLI for managing indexer API keys (#982).
//!
//! Usage:
//!   INDEXER_DATABASE_URL=sqlite://indexer.db cargo run -p keeper-indexer --bin api-keys -- issue --label <LABEL> --rate-limit <RPM>
//!   INDEXER_DATABASE_URL=sqlite://indexer.db cargo run -p keeper-indexer --bin api-keys -- revoke --key-id <KEY_ID>
//!   INDEXER_DATABASE_URL=sqlite://indexer.db cargo run -p keeper-indexer --bin api-keys -- list

use std::str::FromStr;

use anyhow::{bail, Context, Result};
use keeper_indexer::api::auth::{ApiKeys, DEFAULT_RATE_LIMIT_PER_MINUTE};
use sqlx::migrate::Migrator;
use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};

static MIGRATOR: Migrator = sqlx::migrate!("./migrations");

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        bail!("usage: api-keys <issue --label <LABEL> [--rate-limit <N>] | revoke --key-id <ID> | list>");
    }

    let url = std::env::var("INDEXER_DATABASE_URL")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .context("INDEXER_DATABASE_URL must be set")?;

    let options = SqliteConnectOptions::from_str(&url)
        .with_context(|| format!("invalid database url: {url}"))?
        .create_if_missing(true);
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect_with(options)
        .await
        .context("connecting to the database")?;
    MIGRATOR.run(&pool).await.context("applying migrations")?;

    let keys = ApiKeys::new(pool);

    match args[0].as_str() {
        "issue" => {
            let label = flag_value(&args[1..], "--label").context("missing --label <LABEL>")?;
            let rate_limit = match flag_value(&args[1..], "--rate-limit") {
                Some(raw) => raw.parse::<u32>().context("invalid --rate-limit value")?,
                None => DEFAULT_RATE_LIMIT_PER_MINUTE,
            };
            let issued = keys.issue(label, rate_limit).await?;
            // Print plaintext secret exactly once; stored hashes are never exposed.
            println!("key_id: {}", issued.record.key_id);
            println!("label: {}", issued.record.label);
            println!("rate_limit_per_minute: {}", issued.record.rate_limit_per_minute);
            println!("secret: {}", issued.secret);
        }
        "revoke" => {
            let key_id = flag_value(&args[1..], "--key-id").context("missing --key-id <KEY_ID>")?;
            let revoked = keys.revoke(key_id).await?;
            if !revoked {
                bail!("key not found or already revoked: {key_id}");
            }
            println!("revoked: {key_id}");
        }
        "list" => {
            for record in keys.list().await? {
                let status = if record.is_revoked() {
                    "revoked"
                } else {
                    "active"
                };
                println!(
                    "{}\t{}\t{}\trpm={}\tcreated_at={}",
                    record.key_id, record.label, status, record.rate_limit_per_minute, record.created_at
                );
            }
        }
        other => bail!("unknown subcommand: {other}"),
    }

    Ok(())
}

fn flag_value<'a>(args: &'a [String], name: &str) -> Option<&'a str> {
    let mut i = 0;
    while i < args.len() {
        if args[i] == name {
            return args.get(i + 1).map(String::as_str);
        }
        i += 1;
    }
    None
}
