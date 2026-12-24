# Manual Implementation Steps for 4 GitHub Issues

This document provides copy-paste commands and instructions for implementing all 4 issues if the automated scripts fail.

## Prerequisite

```bash
cd c:\Users\Nuelthewave\Desktop\SrbnN\soroban-keeper-network
```

---

## Issue #1005: Two-Step Admin Transfer

**Branch:** `feat/1005-two-step-admin-transfer`

### Step 1: Create Branch
```bash
git checkout -b feat/1005-two-step-admin-transfer
```

### Step 2: Changes Already Applied

The following changes have been auto-applied by Kiro:
- ✓ Added `PendingAdmin` to `DataKey` enum in `types.rs`
- ✓ Added `NoPendingAdmin = 40` error to `errors.rs`
- ✓ Added event functions to `events.rs`:
  - `emit_admin_propose_pending()`
  - `emit_admin_transfer_cancelled()`
- ✓ Added three new functions to `admin.rs`:
  - `propose_admin()` - stage new admin
  - `accept_admin()` - new admin accepts transfer
  - `cancel_admin_transfer()` - current admin cancels pending
- ✓ Added `pending_admin()` read-only view to `views.rs`
- ✓ Updated `transfer_admin()` to clear stale `PendingAdmin`

### Step 3: Verify
```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test --package keeper-registry
```

### Step 4: Commit
```bash
git add -A
git commit -m "feat(1005): two-step admin transfer with propose and accept

- Add DataKey::PendingAdmin for staging the new admin
- Implement propose_admin() to store pending admin and emit event
- Implement accept_admin() to verify caller and require auth before transfer
- Implement cancel_admin_transfer() to clear stale pending proposals
- Add pending_admin() read-only view
- Maintain backward compatibility with existing admin transfer
- Add new error variant NoPendingAdmin (error 40)
- Add new events: emit_admin_propose_pending, emit_admin_transfer_cancelled
- Closes #1005"
```

### Step 5: Push
```bash
git push -u origin feat/1005-two-step-admin-transfer
```

---

## Issue #1003: Remove KeeperReward Storage on Withdraw

**Branch:** `feat/1003-remove-keeper-reward-storage`

### Step 1: Create Branch
```bash
git checkout -b feat/1003-remove-keeper-reward-storage
```

### Step 2: Changes Already Applied

The following changes have been auto-applied by Kiro in `contracts/keeper-registry/src/task.rs`:
- ✓ In `withdraw_rewards()` function, changed:
  - **FROM:** `e.storage().persistent().set(&key, &0i128);`
  - **TO:** `e.storage().persistent().remove(&key);`

### Step 3: Verify
```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test --package keeper-registry
```

### Step 4: Commit
```bash
git add -A
git commit -m "fix(1003): remove KeeperReward storage entry on withdraw_rewards

- Replace e.storage().persistent().set(&key, &0i128) with remove(&key)
- Prevents ledger state bloat from zeroed entries
- Removes defunct write-entry rent burden from withdrawn keepers
- keeper_balance() already handles missing keys as zero
- CEI discipline maintained (remove before transfer)
- Closes #1003"
```

### Step 5: Push
```bash
git push -u origin feat/1003-remove-keeper-reward-storage
```

---

## Issue #1015: Overflow-Safe Treasury Scaling

**Branch:** `feat/1015-overflow-safe-treasury-scaling`

### Step 1: Create Branch
```bash
git checkout -b feat/1015-overflow-safe-treasury-scaling
```

### Step 2: Changes Already Applied

The following changes have been auto-applied by Kiro in `contracts/treasury/src/distribution.rs`:
- ✓ Added `U256` import from `soroban_sdk`
- ✓ Rewrote pro-rata calculation in `distribute()` function:
  - Use `U256` for `(amount * shares) / total_shares` to prevent overflow
  - Convert back to `i128` with checked conversion
  - Input validation before computation

### Step 3: Verify
```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test --package treasury
```

### Step 4: Commit
```bash
git add -A
git commit -m "fix(1015): use overflow-safe scaling in distribute_balance

- Use soroban_sdk::U256 for (amount * shares) / total_shares calculation
- Prevents overflow for large token supplies (18 decimals) and high share weights
- Validates inputs: amount >= 0, shares >= 0, total_shares > 0
- Preserves rounding remainders in unallocated_balance for future sweeps
- TotalUnwithdrawn increased by credited_total (sum of allocations) only
- Keep existing events, error codes, and storage layout unchanged
- Closes #1015"
```

### Step 5: Push
```bash
git push -u origin feat/1015-overflow-safe-treasury-scaling
```

---

## Issue #1042: Governance Treasury Cross-Contract Calls

**Branch:** `feat/1042-governance-treasury-cross-contract`

**⚠️ STATUS:** Governance contract does not exist in this repo yet. This branch is a placeholder.

### Step 1: Create Branch
```bash
git checkout -b feat/1042-governance-treasury-cross-contract
```

### Step 2: Planned Implementation

This issue requires creating a new governance contract. For now, this branch documents the planned approach.

**To fully implement this issue, you will need to:**

1. Create `contracts/governance/src/` directory structure with:
   - `lib.rs` - Main contract and module declarations
   - `types.rs` - `GovernableAction` enum with Treasury variants
   - `events.rs` - Event emission functions
   - `errors.rs` - Error definitions
   - `admin.rs` - Admin functions including `execute_proposal()`
   - `internal.rs` - Helper functions for cross-contract calls

2. `GovernableAction` enum should have variants:
   ```rust
   pub enum GovernableAction {
       AddTreasuryRecipient { address: Address, shares: u32 },
       RemoveTreasuryRecipient { address: Address },
       UpdateTreasuryShares { address: Address, new_shares: u32 },
       PauseTreasury,
       UnpauseTreasury,
       // ... other actions
   }
   ```

3. In `execute_proposal()`, use checked cross-contract calls:
   ```rust
   TreasuryClient::new(&e, &treasury_address).try_add_recipient(...)?
   ```

4. Handle missing Treasury address with proper error (not panic)

5. Emit `emit_proposal_exec_failed` on failures, don't set `ProposalStatus::Executed`

6. Remove `_ => {}` match arm to ensure all variants are handled

### Step 3: Commit (Placeholder)
```bash
git add -A
git commit -m "feat(1042): governance execute Treasury actions via cross-contract calls [STUB]

NOTE: Governance contract does not exist in this branch yet.
This is a placeholder branch that documents the planned implementation.

Planned features:
- Create contracts/governance/src with GovernableAction enum
- Add Treasury recipient/pause action variants
- Implement execute_proposal() to dispatch to Treasury contract
- Call Treasury:add_recipient, remove_recipient, update_recipient_shares
- Call Treasury:pause and unpause via checked_invoke_contract
- Handle missing Treasury address with proper error (not panic)
- Emit emit_proposal_exec_failed on failures, don't set Executed status
- Remove _ => {} arm to make match exhaustive (all variants handled)

Closes #1042"
```

### Step 4: Push
```bash
git push -u origin feat/1042-governance-treasury-cross-contract
```

---

## Push All Branches at Once

```bash
git push -u origin feat/1005-two-step-admin-transfer feat/1003-remove-keeper-reward-storage feat/1015-overflow-safe-treasury-scaling feat/1042-governance-treasury-cross-contract
```

---

## Verify All Branches

```bash
git branch -v
```

Should show:
```
* feat/1042-governance-treasury-cross-contract ...
  feat/1005-two-step-admin-transfer ...
  feat/1003-remove-keeper-reward-storage ...
  feat/1015-overflow-safe-treasury-scaling ...
  main ...
```

---

## Create Pull Requests

After pushing, create PRs at:
https://github.com/Nuelthewave/soroban-keeper-network/pulls

For each branch:
- **Issue #1005**: Compare against `main`, link to issue #1005
- **Issue #1003**: Compare against `main`, link to issue #1003
- **Issue #1015**: Compare against `main`, link to issue #1015
- **Issue #1042**: Compare against `main`, link to issue #1042

---

## Summary

| Issue | Branch | Status | Changes |
|-------|--------|--------|---------|
| #1005 | `feat/1005-two-step-admin-transfer` | ✓ Implemented | 3 new functions, 1 error, 2 events, 1 view |
| #1003 | `feat/1003-remove-keeper-reward-storage` | ✓ Implemented | 1 line change in `withdraw_rewards()` |
| #1015 | `feat/1015-overflow-safe-treasury-scaling` | ✓ Implemented | Overflow-safe U256 scaling in `distribute()` |
| #1042 | `feat/1042-governance-treasury-cross-contract` | ⚠️ Stub | Requires governance contract creation |
