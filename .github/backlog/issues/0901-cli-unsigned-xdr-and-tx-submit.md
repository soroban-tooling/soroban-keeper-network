---
title: "feat(cli): add --unsigned-xdr export and skn tx submit for multisig and air-gapped custody"
labels: [cli, security, enhancement, advanced]
epic: E30
wave: 8
depends_on: [0838]
---

## Summary

Mainnet protocol admins often use Stellar multisig or air-gapped signers rather than hot secret keys on an online CLI host. Add global --unsigned-xdr and --source <G...> flags to output simulated unsigned transaction XDRs without a private key, plus skn tx submit <signed-xdr> to broadcast externally signed envelopes.

## Acceptance criteria

- [ ] Commands opened with --unsigned-xdr --source <G...> simulate the invocation, assemble Soroban footprint/fees, and print base64 XDR (or JSON { unsignedXdr, hash }) without requiring a secret key.
- [ ] skn tx submit <xdr-or-file> validates envelope XDR, enforces --confirm-mainnet on mainnet, submits via Soroban RPC, and polls confirmation.
- [ ] Secret-free execution works across admin, governance, treasury, and deploy commands.

## Files

- `packages/cli/src/args.ts`
- `packages/cli/src/commands/session.ts`
- `packages/cli/src/commands/tx.ts`
- `packages/cli/src/cli.ts`
- `packages/cli/src/help.ts`
