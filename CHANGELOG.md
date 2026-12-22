# Changelog

All notable changes to the Soroban Keeper Network are documented here.
The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Fixed — treasury initialization and TTL guards, registry property tests (E23)

- Treasury mutating calls now enforce `NotInitialized` before any state
  change, and TTLs are renewed consistently on every mutation path.
- Keeper-registry and treasury `VERSION` bumped for E23.
- Added property tests stepping the staking dispute and slashing sequence
  in the keeper registry.

### Added — docs link checking and task lifecycle guide

- `scripts/check-md-links.py`: dependency-free checker for relative links and
  `#anchors` in every tracked Markdown file, run on every PR by the new
  `markdown-links` job in `pr-hygiene.yml`. External links are checked weekly by
  `link-check-external.yml`. See `docs/CI.md`.
- `docs/TASK_LIFECYCLE.md`: state diagram, guards, entry points, emitted events,
  lock-window and deadline rules, and per-transition costs for the five task states.
- Repaired `.github/workflows/pr-hygiene.yml`, which had duplicate top-level
  `on`/`permissions`/`jobs` keys and a truncated `changelog` job from an earlier
  merge, so GitHub never loaded it and none of its jobs ran.
- Fixed 14 existing broken relative links and anchors in Markdown files found by
  the new checker.
### Added — documentation site and integration guide (E20, E22)

- `docs/site/`: an mdBook documentation site that groups the existing Markdown
  into Concepts, Guides, Reference and Operations without moving any source
  file. Build it with `make docs`.
- `.github/workflows/docs.yml`: builds the site on pull requests that touch the
  docs and deploys it to GitHub Pages on pushes to `main`.
- `docs/INTEGRATION_GUIDE.md`: decision guide for protocol teams, with a worked
  reward-sizing calculation.
- `examples/README.md`: examples index and epic E22 retrospective.
- Fixed a broken relative link in `docs/GOVERNANCE_TESTNET_REPORT.md`.

### Added - bounded execution dispute credits (VERSION bumped to 7)

- `PendingReward` is capped at `MAX_PENDING_CREDITS` (50). When the cap is
  reached, `execute_task` finalizes matured credits before appending a new
  one, and returns `TooManyPendingCredits` if no slot can be freed.
- New read-only `max_pending_credits` view lets bots preflight the cap.
- Matured credits are credited to `KeeperReward` in one storage write, with
  one `RewardsFinalized` event per credit.
- `VERSION` bumped from 6 to 7. No existing entry point signature changed.

### Added — optional on-chain condition parameter (VERSION bumped to 6)

- `register_task` now takes a required tenth parameter, `condition: Option<Address>`.
  `None` behaves exactly as before this change; `Some(addr)` attaches an
  optional conditional executor that `execute_task` may consult before execution.
  Any address is permitted — conditions are permissionless, like keepers.
- `BatchTaskParams` now includes `verifier: Option<Address>` and
  `condition: Option<Address>` fields (previously, batch registration always
  attached `None` for verifier and has no condition support yet; this slice
  enables both).
- `KeeperRegistryCrossContract::register_task` builder in `rust-sdk` updated
  with `verifier` and `condition` parameters.
- **This is a breaking ABI change** — every existing `register_task` call site
  must add the new `condition` argument. Batch registration parameters also
  now include two new fields.
- `VERSION` bumped from 5 to 6.
### Added — task conditions (E10, VERSION bumped to 6)

- `register_task` and each `batch_register_tasks` entry now accept an optional
  `condition: Option<Address>` parameter. The persisted `Task` record exposes
  the same field and defaults it to `None` for unconditional tasks.
- `claim_task` evaluates `ITaskCondition::is_met(task_id)` before writing claim
  state. A false or failed check rejects with `ConditionNotMet`, leaves the
  task pending, and emits the versioned `ConditionNotMet` event containing the
  task ID and condition address.
- `TaskRegistered` now includes the optional condition address. Contract
  `VERSION` is 6 because the registration ABI, stored task schema, and event
  payload changed.
- Tasks may carry an optional condition contract implementing
  `ITaskCondition::is_met(task_id) -> bool`. `claim_task` evaluates it before
  writing claim state; `false`, a missing contract, or a failed invocation
  rejects with `ConditionNotMet` and leaves the task pending.
- `batch_register_tasks` accepts a condition on every entry and uses the same
  validation helper as `register_task`. Mixed conditioned and unconditional
  batches are covered by contract tests.
- `TaskRegistered` now includes the optional condition address and rejected
  checks emit `ConditionNotMet` with `(task_id, condition)`. The indexer stores
  both, returns the condition from `GET /tasks/{task_id}`, and counts condition
  rejections. Historical four-field registration events decode with a null
  condition.
- Contract `VERSION` is now 6 because the task struct, registration argument,
  and registration event payload changed. See
  `docs/TASK_CONDITIONS_DESIGN.md` and
  `docs/TASK_CONDITIONS_SECURITY_REVIEW.md` for the interface, trust boundary,
  security review, and E10 retrospective.

### Added — rust-sdk call context on every error (0345)

- Every error `KeeperClient` and `KeeperRegistryClient` return now carries
  the failing method's name and a debug representation of its non-secret
  arguments (`rust-sdk/src/error.rs`'s `CallContext`), so a caller's log is
  self-explanatory without separately logging the call site. The context is
  attached once at the `read`/`write` chokepoints (RPC client) and per
  method (Env client); `.root()` unwraps to the underlying variant and
  `.context()` exposes the call.
- Secret hygiene: only contract arguments are ever formatted — the signer
  is configuration, not an argument. New `Redacted<T>` wrapper prints
  `<redacted>` from both `Debug` and `Display` for key material held inside
  signer implementations, and a test triggers a signing failure from a
  seed-holding signer and asserts the seed's bytes appear nowhere in the
  formatted error chain, in decimal, hex, or byte-literal form.


### Added — treasury contract initial release (E08)

- The treasury contract is introduced with its own `VERSION` constant starting at 1.
- No changes to the registry's `sweep_fees` behavior were necessary, so its version remains unchanged.
### Added — treasury fee routing (E08)

- New `contracts/treasury` crate (`keeper-treasury`, `VERSION = 1`): splits
  swept protocol fees across up to 10 recipients by fixed basis-point
  shares. Entry points `initialize`, `set_recipients`, `distribute`,
  `withdraw` and `transfer_admin`, and views `version`, `recipients`,
  `recipient_balance`, `undistributed` and `total_distributed`. A recipient
  set must sum to exactly 10,000 bps and is rejected otherwise, never
  normalized. The first recipient absorbs the rounding remainder. See
  `docs/TREASURY_DESIGN.md`.
- The registry is unchanged: `sweep_fees` stays a plain transfer, and the
  treasury is used by sweeping to its address.

### Security — reputation review (E07)

- `docs/REPUTATION_SECURITY_REVIEW.md` covers self-dealing, decay timing
  and the eligibility floor. All three apply, and each is recorded as a
  known limitation with a proposed mitigation. No contract behavior changed.

### Added — staking and slashing (E06)

- Contract `VERSION` bumped `4` → `5`. This is an additive change: no
  existing entry point's signature changed, so integrators do not need a
  v2-family contract upgrade just to keep existing functionality working.
- New entry points: `stake_deposit`, `initiate_unbond`, `withdraw_stake`,
  admin `slash`, `set_min_stake`, `raise_slash_appeal`,
  `resolve_slash_appeal`. See `docs/STAKING_DESIGN.md` for the full design
  (slashing is dispute-based, not automatic — E04's on-chain verifier work
  never landed, so there is nothing to trigger a slash from automatically)
  and exact semantics.
- New read-only views: `keeper_stake`, `pending_unbond`, `min_stake`,
  `get_slash`.
- New events: `StakeDeposited`, `UnbondInitiated`, `StakeWithdrawn`,
  `Slashed`, `MinStakeUpdated`, `SlashAppealRaised`, `SlashAppealResolved`.
  See the README events table.
- New error variants: `InsufficientStake`, `UnbondNotReady`,
  `UnbondAlreadyPending`, `NoPendingUnbond`, `MinStakeNotMet`,
  `SlashNotFound`, `AppealWindowClosed`, `AppealAlreadyRaised`,
  `NotSlashedKeeper`.
- `claim_task` gains an opt-in minimum-stake gate: rejects with
  `MinStakeNotMet` when an admin has configured `set_min_stake` above zero
  and the calling keeper's current bonded stake (excluding anything
  mid-unbond) is below it. Defaults to no requirement, matching
  `min_reward`'s existing opt-in posture on the task side.
- New fuzz target `staking` (`fuzz/fuzz_targets/staking.rs`) exercising
  `stake_deposit`/`initiate_unbond`/`slash` across the full `i128` range,
  including the partial-unbond-then-over-slash boundary.
- New entry points (issue 0293 / #421): admin `set_dispute_window`, owner
  `dispute_execution`, admin `resolve_execution_dispute`. When the admin
  configures a non-zero dispute window, `execute_task` credits are held as
  a `PendingCredit` (new read-only views `pending_reward`,
  `dispute_window`) instead of landing directly in the keeper's
  withdrawable balance; `withdraw_rewards` finalizes any undisputed credit
  whose window has elapsed before reading the balance. Disabled (`0`, the
  default) is byte-identical to the unmodified wave-1 MVP behavior of
  immediate withdrawability. See `docs/STAKING_DESIGN.md` §4.2. New error
  variants `NoPendingCredit`, `ExecutionAlreadyDisputed`,
  `DisputeWindowClosed`, `NoDisputedCredit`. New events
  `DisputeWindowUpdated`, `ExecutionDisputed`, `ExecutionDisputeResolved`,
  `RewardsFinalized`.
- **Fix**: an upheld execution dispute (`resolve_execution_dispute`,
  `uphold_dispute: true`) now credits the forfeited reward to
  `fees_accrued` instead of silently dropping it. The credit's
  `net_reward` was already carved out of the task's escrow at
  `execute_task` time, and the tokens never leave the contract on an
  upheld dispute (the keeper is deliberately never paid), so leaving it
  unrouted would have permanently stranded real token balance that no key
  could reach again. Caught by the I-1 property test below while
  extending `assert_solvent`, not observed in production (this contract
  has not yet been deployed).
- I-1 (solvency, `docs/ARCHITECTURE.md`) extended (issue 0294 / #422):
  `assert_solvent` now also sums each keeper's bonded stake
  (`keeper_stake`), anything mid-unbond (`pending_unbond`), and any
  not-yet-finalized execution credits (`pending_reward`) against the token
  balance, alongside the pre-existing open escrow, keeper balances, and
  accrued fees terms. New property test
  `property_i1_solvency_holds_with_stake_unbond_slash_and_dispute_window`
  (`contracts/keeper-registry/src/test/property.rs`) randomizes stake
  deposits, partial/full unbonds, admin slashes with randomized appeal
  outcomes, and dispute-window-held executions with randomized dispute
  outcomes, asserting solvency after every step rather than only at the
  end.
- rust-sdk (issue 0299's TypeScript coverage counterpart, issue 0206's
  argument-type discipline / #428): `KeeperClient` gains one method per
  staking and dispute-window entry point and view (`stake_deposit`,
  `initiate_unbond`, `withdraw_stake`, `slash`, `raise_slash_appeal`,
  `resolve_slash_appeal`, `set_min_stake`, `set_dispute_window`,
  `dispute_execution`, `resolve_execution_dispute`, `keeper_stake`,
  `pending_unbond`, `min_stake`, `get_slash`, `dispute_window`,
  `pending_reward`), all on the existing `KeeperClient` struct (no separate
  staking client type) and routed through the existing
  `ClientError::ContractError` path, so every new `KeeperError` variant
  this epic introduced is reachable exactly like any pre-existing one.
  New integration test file `rust-sdk/tests/staking.rs` covering stake,
  unbond/withdraw, slash plus both appeal outcomes, the min-stake gate,
  and the dispute window plus both dispute-resolution outcomes.

### Added — indexer service scaffold (E14)

- New workspace member `indexer/` (`keeper-indexer`): the runnable, empty
  service issue 0219 asks for — prove the plumbing from
  `docs/INDEXER_DESIGN.md` before any event-specific logic. It validates
  configuration with the keeper bot's `requireEnv` discipline (every failure
  names the variable and the reason; `DATABASE_URL` is never echoed),
  connects Postgres and runs the (currently empty) sqlx migration set,
  health-checks the RPC, then polls `getEvents` for the configured contract
  with full cursor pagination and logs each raw event unparsed. The schema
  arrives with 0220–0222; idempotent per-event ingestion with 0230.
### Documented — event indexer design (E14)

- `docs/INDEXER_DESIGN.md` opens epic E14: the decision record issues 0219
  onward implement against. Decides polling `getEvents` with a persisted,
  transactional cursor and full pagination (fixing the two scan bugs the
  keeper bot documents, 0032 and 0038, rather than inheriting them);
  PostgreSQL via `sqlx` from a new Rust workspace member; no reorg
  machinery (SCP finality — RPC misbehaviour is absorbed by keyed,
  replayable ingestion instead); backfill as the same loop from
  `INDEXER_START_LEDGER`; a read-only REST surface derived from the three
  named consumers; and the exact schema — a raw `events` table keyed by the
  RPC's TOID-derived event id as the idempotency boundary, with `tasks`,
  `keepers`, and `admin_state` as rebuildable projections. Covers all
  fifteen events from `events.rs` by name with their exact payload fields
  (the README's event table currently also lists two verifier events that
  do not exist in code; the schema follows the code).
### Added — verifier event emission (#118)

- Added event emission helper functions and event specifications for task verifier lifecycle:
  1. `emit_verifier_attached(&Env, task_id, verifier)` with topic `("vattach", "task")` and data `(task_id: u64, verifier: Address)` emitted on task registration when an optional verifier is attached, preserving the backwards-compatible 4-tuple schema of `TaskRegistered`.
  2. `emit_verifier_updated(&Env, task_id, old_verifier, new_verifier)` with topic `("vupdate", "task")` and data `(task_id: u64, old_verifier: Option<Address>, new_verifier: Option<Address>)` matching the standard `(old, new)` before/after update pattern.
  3. `emit_task_verification_failed(&Env, task_id, keeper)` with topic `("verfail", "task")` and data `(task_id: u64, keeper: Address)`.
- Updated `README.md` events table and added unit tests in `test/events.rs`.
### Documented — permissionless verifiers with advisory curated registry (#117)

- Documented architectural decision in `docs/VERIFIER_DESIGN.md` addressing the tension between permissionless verifier attachment and keeper griefing protection.
- Decided on fully permissionless verifier attachment at the core contract level (no admin allow-list gating `register_task` or `execute_task`), with an advisory on-chain admin-curated vetted verifier list for keeper bots and dApp UIs to query as a trust signal.
- Scoped follow-up implementation issue for the advisory vetted verifier registry views and admin mutation methods.

### Added — keeper-bot verifier capability and profitability checks (#116)

- Keeper bot now checks tasks before claiming to ensure:
  1. A proof-generation strategy exists for the task's attached verifier kind/contract (via `VERIFIER_STRATEGIES` or `checkVerifierSupport`), skipping unsupported verifiers rather than attempting and failing.
  2. The task satisfies the profitability margin configured via `MIN_PROFIT_MARGIN_STROOPS`, factoring in claim fee, execute fee, and verifier resource fee (estimated or simulated via `IKeeperVerifier::verify`).
- Tasks skipped due to unsupported verifiers or unprofitability are logged with explicit rationale so operators can differentiate between lack of tasks and unserviceable/unprofitable verifiers.

### Added — bounded batch task reads (#25)

- New read-only views `get_tasks(ids)` and `get_tasks_range(from, count)` let
  an indexer or keeper bot inspect many tasks in one call instead of one RPC
  round trip per task. Both are bounded by `MAX_BATCH_READ` (50) and return
  the new `BatchTooLarge` error when exceeded, rather than silently truncating
  a page — a clipped result is indistinguishable from the end of a range.
- The result is positionally aligned with the request: entry `i` is
  `Some(task)` if the id at position `i` exists and `None` if it does not, so
  one missing id does not fail the whole call. `Vec<Option<Task>>` is used
  rather than a compacted `Vec<Task>` because `Task` carries no `task_id`,
  which would make the mapping from result back to requested id unrecoverable.
- No storage iteration is introduced: every read is still O(1) by key against
  `DataKey::Task(id)`, and the caller supplies the bounded key set.
- `get_tasks_range` rejects a window whose last id would exceed `u64::MAX` with
  `ArithmeticOverflow` rather than wrapping around to low-numbered tasks. A
  window ending exactly on `u64::MAX` is still accepted.
- `Task` now derives `PartialEq`/`Eq`, matching `TaskType` and `TaskStatus`, so
  batched results can be compared. Additive only — no XDR or behaviour change.
- `VERSION` is deliberately unchanged: these are purely additive read-only
  views and no existing function's behaviour is affected.

### Documented — protocol fee rounding guarantee (#26)

- `split_reward`'s rounding direction is now a stated guarantee rather than an
  undocumented artifact of integer division: the fee is
  `floor(reward * fee_bps / 10_000)` and the keeper receives the remainder, so
  the protocol can never collect more than the nominal rate and the error is
  bounded by one stroop per execution, always in the keeper's favour.
- The `min_reward` / `fee_bps` dust threshold is documented in the README
  tokenomics section: the fee is non-zero only once
  `min_reward >= ceil(10_000 / fee_bps)`. Below that the protocol earns
  nothing on a task while still bearing its storage cost — a relationship
  between two parameters that were previously set independently.
- Boundary tests pin the behaviour at `reward = 1`, the first reward yielding a
  non-zero fee, `fee_bps = 0`, and `fee_bps = 10_000`. No behaviour change.

### Added — optional on-chain proof verifier (VERSION bumped to 4)

Epic E04's core verifier-gating slice. Full design rationale:
[docs/VERIFIER_DESIGN.md](docs/VERIFIER_DESIGN.md).

- `register_task` now takes a required eighth parameter,
  `verifier: Option<Address>`. `None` behaves exactly as before this change;
  `Some(addr)` attaches an `IKeeperVerifier`-implementing contract that
  `execute_task` calls before crediting the keeper, rejecting with the new
  `VerificationFailed` (24) error (and a `TaskVerificationFailed` event) if it
  returns `false` or panics — a panicking verifier is caught via
  `try_invoke_contract`/the generated client's `try_verify`, never aborting
  the transaction, so the task stays `Claimed` and retryable (or falls back
  to `expire_task` at the deadline) rather than being bricked. This is a
  breaking ABI change — every existing `register_task` call site must add the
  new argument.
- New event: `TaskVerificationFailed` (`("verfail", "task")`).
- `VERSION` bumped from 3 to 4.
- Not included in this slice (tracked as separate follow-up issues): the
  reference verifiers (signature/oracle/tx-inclusion) and an admin-curated
  allowlist.

### Added — batch task registration (VERSION bumped to 3)

Epic E05's batch-registration slice. Full design rationale and integrator
guidance: [docs/BATCH_OPERATIONS.md](docs/BATCH_OPERATIONS.md).

- **`batch_register_tasks(owner, tasks, max_total_reward) -> Vec<u64>`** —
  registers many tasks in one transaction under a **single** owner auth,
  amortizing the per-call overhead (auth, instance TTL bump) `register_task`
  otherwise pays once per task across N separate transactions. Task ids are
  returned in the same order as the input entries, so a caller can zip its own
  worklist against the result.
- **`BatchTaskParams`** — one batch entry: the same fields `register_task`
  takes, minus `owner` (shared across the batch).
- **`max_total_reward` ceiling** — an explicit, human-readable cap on the total
  escrow a batch may pull from the owner, checked against the sum of the
  batch's rewards *before* any transfer occurs. Set it to the exact sum of the
  batch you are submitting; padding it only widens the window in which the call
  could move more escrow than was reviewed
  ([docs/BATCH_OPERATIONS.md](docs/BATCH_OPERATIONS.md) §7).
- **No partial success** — if any entry fails validation, or the batch exceeds
  either ceiling, the entire call is rejected: zero tasks registered, zero
  escrow moved. Integrators never have to reconcile "how many of my N tasks
  actually landed" (§3).
- **`MAX_BATCH_SIZE` = 50, and a `max_batch_size()` view** — a batch larger
  than this is rejected with a typed `BatchTooLarge` error rather than failing
  as opaque host-level resource exhaustion.

  ⚠️ **Practical limit for integrators.** 50 is a **conservative guard, not an
  empirically measured ceiling** — measuring the real limit against Soroban's
  per-transaction CPU and ledger-write budgets is still open as backlog issue
  0104, and this constant should be revised once that lands. Two things follow
  for anyone integrating today: (1) read the cap from the contract via
  `max_batch_size()` rather than hardcoding 50, so a later revision does not
  silently break your chunking; and (2) **entry count is only half the story** —
  each entry writes a `Task` whose `calldata` may be up to `MAX_CALLDATA_LEN`
  (1024) bytes, so 50 maximum-sized entries is already ~50 KB of ledger writes
  before the per-entry token transfer and event are counted. A batch that
  combines large payloads *and* many entries can exhaust the transaction budget
  below the 50-entry cap; size against your own payloads, not just the count.
- **New error variants** (these are the ABI change `VERSION` exists to signal):
  - `BatchTooLarge` (21) — more than `MAX_BATCH_SIZE` entries.
  - `EmptyBatch` (22) — empty `tasks` vector; rejected rather than treated as a
    silent no-op, so a caller whose off-chain filter produced nothing finds out
    instead of paying for a transaction that registered nothing.
  - `BatchRewardCeilingExceeded` (23) — the batch's reward sum exceeded
    `max_total_reward`.
- A new public entry point plus three new error variants change the contract's
  ABI — `VERSION` bumped from 2 to 3.
- **Unchanged by design:** batch-registered tasks are ordinary tasks. Each
  entry's escrow is transferred and recorded per task, so `cancel_task` and
  `expire_task` refund each one independently of the rest of its batch; nothing
  about how a task was created affects claim, execution, or refund.
- Per-entry validation is shared with `register_task` through one internal
  helper, so a batch can never accept a task shape a single registration would
  reject.

### Added — escrow-transfer batching study

- [docs/BATCH_OPERATIONS.md](docs/BATCH_OPERATIONS.md) §9: can
  `batch_register_tasks`' N escrow transfers be collapsed into one? Finds that
  per-task escrow is already bookkeeping over a pooled balance, so the collapse
  is accounting-neutral — per-task refunds and the I-1 solvency invariant are
  untouched. Estimates a single token transfer at ~155k CPU instructions (by
  differencing structurally identical entry points in the resource baseline),
  making the transfers ~60% of a 50-entry batch's CPU cost. Recommends
  implementing, gated on issue 0104's measurement, and flags the one real
  hazard it introduces: the sum becomes the money, so a totalling bug becomes
  a silent solvency violation rather than a wrong ceiling check. Filed as
  backlog issue 0202.

### Added — batch cancel feasibility study

- [docs/BATCH_OPERATIONS.md](docs/BATCH_OPERATIONS.md) §10: is a
  `batch_cancel_tasks` worth building, given that issue 0099's cross-keeper
  race objections do not apply to a single-owner, single-auth operation?
  Recommends building it, ranked below issues 0104 and 0202, and filed as
  backlog issue 0203. The reentrancy question is answered rather than assumed
  away: batching turns one re-entry window into N, and a "gather, then refund"
  structure copied from `batch_register_tasks` is a **double-spend** — a
  re-entrant cancel of a not-yet-reached task refunds it, and the outer loop
  then refunds its stale cached copy again. Each task must be loaded fresh
  inside the loop; collapsing the refunds into one transfer after all effects
  removes the window class entirely.

### Fixed — restore work silently reverted by an unrelated merge

- `split_reward`'s return type (`Result<(i128, i128), KeeperError>`) and its
  three call sites, a missing closing brace in
  `contracts/keeper-registry/src/test.rs`, and `docs/CI.md` had all been
  silently reverted/deleted by an unrelated commit (`fee3b2d`, ostensibly a
  keeper-bot lint fix), leaving `keeper-registry` unable to compile at all.
  Restored to the state an earlier fix (`038f6c7`) had already established.

### Added — batch claim/execute feasibility study

- [docs/BATCH_OPERATIONS.md](docs/BATCH_OPERATIONS.md): naive all-or-nothing
  batch claiming is strictly worse than independent claims under Soroban's
  transaction atomicity; recommends `claim_first_available` instead
  (backlog issue 0101, already scoped) and defers batch execute pending
  epic E04 (backlog issue 0201, filed alongside this study).

### Added — advisory CI: fuzz jobs, resource cost report

- `fuzz-pr` (`ci.yml`): runs every registered `cargo-fuzz` target for 60s on
  PRs touching `contracts/keeper-registry/` or `fuzz/`.
- `fuzz-nightly` (`.github/workflows/fuzz-nightly.yml`): the same targets
  for 15 minutes each, on a daily schedule, with a persistent cached corpus.
- `resource-cost` (`ci.yml`): reports CPU instructions and memory bytes per
  state-changing entry point via `soroban-sdk`'s budget testutils, diffed
  against a checked-in baseline.
- Both documented in [docs/CI.md](docs/CI.md) (restored — see Fixed above).

### Added — partial verifier resource cost catalog

- [docs/VERIFIERS.md](docs/VERIFIERS.md): baseline (no-verifier) measurement
  methodology in place; per-verifier deltas blocked pending epic E04's
  reference verifiers, which do not exist in this repo yet.

### Fixed — task parameter validation

- `register_task` now rejects `lock_ledgers` outside `[MIN_LOCK_LEDGERS,
  MAX_LOCK_LEDGERS]` and `ttl_ledgers` below `MIN_TTL_LEDGERS`, returning the
  new `InvalidTaskParams` error. Previously a `lock_ledgers` of `0` let any
  keeper instantly re-claim a task from another keeper, an oversized
  `lock_ledgers` let one unresponsive keeper hold a task hostage until the
  deadline, and a `ttl_ledgers` of `0` risked stranding escrowed funds.

### Added — calldata size bound (VERSION bumped to 2)

- `register_task` now rejects `calldata` larger than `MAX_CALLDATA_LEN`
  (1024 bytes) with a new `CalldataTooLarge` error. Previously `calldata` was
  unbounded, so a task owner could register a payload that every later
  lifecycle call (`claim_task`, `execute_task`, the permissionless
  `expire_task`) would have to re-read and re-write in full, pushing the
  storage and re-serialisation cost onto keepers and passers-by rather than
  the owner who chose the payload size.
- Empty `calldata` is intentionally still accepted; documented in the README.
- Adding `CalldataTooLarge` changes the contract's error ABI — `VERSION`
  bumped from 1 to 2.

### Added — live testnet deployment

- Deployed `KeeperRegistry` to Stellar testnet
  (`CDJOYHBS7C2PVJS47BTRDLGBNG2YOE43VX6Y3EWIZPPPKOPRNYQQ54U4`) and ran a full
  register → claim → execute → withdraw cycle on-chain.
- Added [docs/DEMO.md](docs/DEMO.md) (transaction-by-transaction trace) and
  [DEPLOYMENTS.md](docs/DEPLOYMENTS.md) (canonical address record); surfaced the live
  deployment in the README.

### Added — contract capabilities & views

- `increase_reward` — owners can top up a task bounty (Pending/Claimed).
- `extend_deadline` — owners can push out a task's deadline.
- `set_min_reward` + `min_reward` view — admin-set anti-dust floor for new tasks.
- `is_claimable` view — cheap keeper-side eligibility check.
- `version` view + `VERSION` constant for ABI detection.
- Governance events on pause/unpause, fee change, and admin transfer, plus
  `topup`/`extend` task events.

### Added — tests

- `split_reward` accounting-invariant sweep (conservation, bounds, formula).
- Multi-keeper end-to-end conservation test across execute/expire/cancel.
- Test count grown from 38 to 52.

### Added — contributor infrastructure

- CONTRIBUTING-facing repo setup: `.editorconfig`, `rustfmt.toml`, `.gitignore`,
  Code of Conduct, issue templates (bug / feature / good-first-issue) + chooser,
  PR template, `CODEOWNERS`, a Wave-Program label taxonomy, and a `Makefile`.
- `docs/ARCHITECTURE.md` and `docs/DEPLOYING.md`; README documentation index.
- `scripts/optimize.sh` build/optimize helper.

### Changed

- CI: concurrency control (cancels superseded runs) and `--locked` builds.
- Repository references updated to the `soroban-tooling` org.

### Fixed

- Cleared all compiler and `clippy -D warnings` findings and applied `rustfmt`
  so the CI lint/format gates pass. Removed the ignored child-manifest
  `[profile.release]`.

### Added — MVP contract feature-complete

The `KeeperRegistry` contract's core lifecycle is now fully implemented and
tested (38 unit tests, full happy-path and error-path coverage):

- **`claim_task`** — permissionless first-come-first-served claiming, with
  re-claim allowed only after the prior claimer's lock window elapses.
- **`execute_task`** — execution-proof submission, reward split between keeper
  and protocol fee, and CEI-safe keeper crediting.
- **`cancel_task`** — owner reclaims escrow of a still-Pending task.
- **`expire_task`** — permissionless deadline enforcement; anyone can refund a
  stuck task's escrow to its owner after the deadline.
- **`withdraw_rewards`** — keeper pulls its accrued balance (balance zeroed
  before transfer to prevent re-entrant double-spend).
- **`sweep_fees`** + `FeesAccrued` accumulator — admin moves accrued protocol
  fees to a treasury; can never touch task escrow or keeper balances.
- **Admin controls** — `pause`/`unpause` (funds-recovery paths stay open during
  a pause), `set_fee_bps` (bounded, future-effective), `transfer_admin` (dual
  auth to prevent lock-out), and `upgrade`.
- **Views** — `fees_accrued`, alongside the existing task/keeper/state views.

### Added — keeper-bot

- Retry with exponential back-off + jitter on transient RPC errors, skipping
  retries on permanent contract errors.
- Graceful shutdown (SIGINT/SIGTERM) that drains the in-flight round so a task
  is never left claimed-but-unexecuted.
- Optional permissionless expiry of past-deadline tasks to refund owners.

### Fixed

- Pinned `ed25519-dalek` to 2.2.0 and committed `Cargo.lock` so the test build
  is reproducible (`soroban-env-host` was resolving an incompatible 3.0.0).
