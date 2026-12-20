# Epic E20 Retrospective — Documentation & Docs Site

This retrospective closes Epic E20 by recording the guides and reference documents shipped, the static documentation site outcome, and the remaining documentation gaps tracked as follow-ups.

## Docs Site Outcome

The repository now ships a static [mdBook](https://rust-lang.github.io/mdBook/) documentation site configured under `docs/site/` without moving source Markdown files out of `docs/` or package directories:

- [`docs/site/book.toml`](book.toml) — mdBook site configuration.
- [`docs/site/src/SUMMARY.md`](src/SUMMARY.md) — Single source of truth for navigation across **Concepts**, **Guides**, **Reference**, and **Operations**.
- [`docs/site/stage.mjs`](stage.mjs) — Stages `docs/*.md` and package READMEs into `src/` at build time and rewrites relative links.
- [`docs/site/build.sh`](build.sh) — Build entry point invoked by `make docs` and `make docs-serve`.
- [`.github/workflows/docs.yml`](../../.github/workflows/docs.yml) — Builds the site on docs pull requests and deploys to GitHub Pages on pushes to `main`.

## Shipped Guides & Reference Documentation

### Concepts
- [Architecture](../ARCHITECTURE.md)
- [Storage layout](../STORAGE_LAYOUT.md)
- [Task conditions design](../TASK_CONDITIONS_DESIGN.md)
- [Verifier design](../VERIFIER_DESIGN.md)
- [Oracle design](../ORACLE_DESIGN.md)
- [Staking design](../STAKING_DESIGN.md)
- [Reputation design](../REPUTATION_DESIGN.md)
- [Treasury design](../TREASURY_DESIGN.md)
- [Governance design](../GOVERNANCE_DESIGN.md)
- [Indexer design](../INDEXER_DESIGN.md)
- [Keeper bot v2 design](../KEEPER_BOT_V2_DESIGN.md)
- [Keeper bot condition requirements](../KEEPER_BOT_CONDITION_REQUIREMENTS.md)

### Guides
- [Integration guide](../INTEGRATION_GUIDE.md)
- [Live testnet demo](../DEMO.md)
- [Batch operations](../BATCH_OPERATIONS.md)
- [Oracle guide](../ORACLE_GUIDE.md)
- [Verifier guide](../VERIFIERS.md)
- [Keeper bot v2 migration](../KEEPER_BOT_V2_MIGRATION.md)

### Reference
- [Contract events](../EVENTS.md)
- [Treasury events](../TREASURY_EVENTS.md)
- [Governance events](../GOVERNANCE_EVENTS.md)
- [Indexer schema](../INDEXER_SCHEMA.md)
- [Contract errors](../ERRORS.md)
- [CLI reference](../CLI.md)
- [CLI design](../CLI_DESIGN.md)
- [Deployments record](../DEPLOYMENTS.md)

### Operations & Security Reviews
- [Deploying the registry](../DEPLOYING.md)
- [Deploying the indexer](../INDEXER_DEPLOYMENT.md)
- [Continuous integration](../CI.md)
- [Fuzzing](../FUZZING.md)
- [Mutation testing](../MUTATION_TESTING.md)
- [Audit scope](../AUDIT_SCOPE.md)
- [Governance audit scope](../GOVERNANCE_AUDIT_SCOPE.md)
- [Governance testnet report](../GOVERNANCE_TESTNET_REPORT.md)

## Remaining Gaps & Follow-Ups

- **Error reference in site navigation:** [`docs/ERRORS.md`](../ERRORS.md) is maintained and enforced by [`scripts/check-error-docs.sh`](../../scripts/check-error-docs.sh), and should be added to [`src/SUMMARY.md`](src/SUMMARY.md) under **Reference**.
- **Mainnet launch documentation:** Populating mainnet addresses/hashes in [`docs/DEPLOYMENTS.md`](../DEPLOYMENTS.md), mainnet operator/integrator onboarding checklists, and v1.0.0 release notes remain tracked in the mainnet launch epic.
- **Unmerged E23–E25 updates:** Updating [`docs/GOVERNANCE_DESIGN.md`](../GOVERNANCE_DESIGN.md), [`docs/GOVERNANCE_SECURITY_REVIEW.md`](../GOVERNANCE_SECURITY_REVIEW.md), [`docs/TASK_CONDITIONS_DESIGN.md`](../TASK_CONDITIONS_DESIGN.md), and [`docs/ORACLE_GUIDE.md`](../ORACLE_GUIDE.md) follows the corresponding contract PRs once merged.
- **GitHub Pages one-time setup:** A repository maintainer must set **Settings → Pages → Source** to **GitHub Actions** to activate automated publishing from [`.github/workflows/docs.yml`](../../.github/workflows/docs.yml).
