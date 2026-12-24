---
title: "fix(dashboard): clear stale pending XDR and handle Freighter account or network switches safely"
labels: [dashboard, security, bug, intermediate]
epic: E31
wave: 8
depends_on: []
---

## Summary

In apps/dashboard/src/wallet/WalletProvider.tsx, WatchWalletChanges updates account and walletPassphrase asynchronously, while makeAdapters stores pending registerTask XDR in a closure variable recreated on dependencies. If Freighter changes network or account mid-flow, WalletControl should surface an explicit recovery banner and prevent stale signing prompts. Add explicit disconnect/reconnect recovery and state reset on wallet change events.

## Acceptance criteria

- [ ] Switching Freighter account or network immediately invalidates any estimated registration XDR and resets form fee estimates.
- [ ] WalletControl renders a clear wrong-network banner with expected vs active network passphrases when wrongNetwork is true.
- [ ] Unit tests simulate WatchWalletChanges callbacks and verify stale pending transactions are rejected.

## Files

- `apps/dashboard/src/wallet/WalletProvider.tsx`
- `apps/dashboard/src/wallet/WalletControl.tsx`
- `apps/dashboard/src/pages/RegisterTask.tsx`
