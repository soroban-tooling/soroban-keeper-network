---
title: "fix(treasury): remove RecipientShares and RecipientBalance entries when zeroed"
labels: [contract, performance, enhancement, good-first-issue]
epic: E23
wave: 6
depends_on: []
---

## Summary

Treasury::remove_recipient in contracts/treasury/src/admin.rs writes 0u32 to DataKey::RecipientShares(recipient) instead of removing the key, and Treasury::withdraw in contracts/treasury/src/distribution.rs writes 0i128 to DataKey::RecipientBalance(recipient) instead of removing it. Removing both entries eliminates dead persistent state while preserving RecipientReceivedTotal lifetime metrics.

## Acceptance criteria

- [ ] remove_recipient calls e.storage().persistent().remove(&DataKey::RecipientShares(recipient.clone())) while leaving RecipientBalance and RecipientReceivedTotal intact.
- [ ] withdraw calls e.storage().persistent().remove(&DataKey::RecipientBalance(recipient.clone())) before transferring funds.
- [ ] recipient_shares and recipient_balance views continue returning 0 for removed keys, verified in contracts/treasury/src/test/recipients.rs.

## Files

- `contracts/treasury/src/admin.rs`
- `contracts/treasury/src/distribution.rs`
- `contracts/treasury/src/test/recipients.rs`
