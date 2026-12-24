---
title: "fix(sdk-ts): harden CONTRACT_ERROR_PATTERN and diagnostic event error extraction against live RPC responses"
labels: [ts-sdk, bug, testing, intermediate]
epic: E28
wave: 8
depends_on: [0817, 0825]
---

## Summary

decodeKeeperErrorCode, decodeTreasuryErrorCode, and decodeGovernanceErrorCode rely on CONTRACT_ERROR_PATTERN (/Error(Contract,\s*#(\d+))/) and object traversal of simulation/diagnostic responses. Verify and update pattern matching and base64 XDR diagnosticEventsXdr decoding against live Stellar testnet/RPC v22+ error payloads so contract rejections never degrade into opaque RPC errors.

## Acceptance criteria

- [ ] Error decoders handle both simulation HostError strings and failed transaction diagnosticEventsXdr (including base64-encoded XDR strings as well as parsed xdr.DiagnosticEvent instances).
- [ ] Shared or consistent error-extraction fixtures cover KeeperRegistry, Treasury, and Governance contract rejections.
- [ ] Tests in errors.test.ts, treasury.test.ts, and governance.test.ts assert exact error code extraction on captured Soroban RPC error payloads.

## Files

- `packages/sdk-ts/src/errors.ts`
- `packages/sdk-ts/src/treasury/errors.ts`
- `packages/sdk-ts/src/governance/errors.ts`
- `packages/sdk-ts/src/errors.test.ts`
