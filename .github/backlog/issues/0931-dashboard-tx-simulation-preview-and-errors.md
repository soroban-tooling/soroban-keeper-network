---
title: "feat(dashboard): add wallet transaction pre-sign simulation preview and KeeperErrorCode decoder"
labels: [dashboard, security, enhancement, intermediate]
epic: E31
wave: 8
depends_on: [0924]
---

## Summary

Currently only RegisterTaskPage shows a simulated fee before calling Freighter signTransaction, while KeeperActions and OwnerActions submit directly without previewing fees or decoding numeric KeeperContractError codes. Add a shared transaction preview confirmation state and integrate decodeKeeperErrorCode across WalletProvider and OwnerActions.tsx. Surface exact human-readable contract error explanations instead of generic regex fallbacks.

## Acceptance criteria

- [ ] KeeperActions and OwnerActions display simulated resource fee and target contract/network summary before opening Freighter.
- [ ] plainContractError in OwnerActions.tsx and KeeperActions.tsx decodes numeric KeeperErrorCode values from RPC simulation failures.
- [ ] Unit tests verify every KeeperErrorCode maps to a clear operator message.

## Files

- `apps/dashboard/src/wallet/WalletProvider.tsx`
- `apps/dashboard/src/components/OwnerActions.tsx`
- `apps/dashboard/src/components/KeeperActions.tsx`
- `apps/dashboard/src/components/OwnerActions.test.ts`
