---
title: "security(scripts): eliminate DEPLOYER_SECRET_KEY CLI argument exposure in deploy scripts"
labels: [security, tooling, bug, advanced]
epic: E33
wave: 9
depends_on: [0970]
---

## Summary

scripts/deploy.sh passes --source "$DEPLOYER_SECRET_KEY" directly on the stellar contract command line, exposing raw Stellar secret seeds in process listings (ps aux) and risking shell/log leakage. Replace raw secret arguments with Stellar CLI named identities (--identity / DEPLOYER_IDENTITY), hardware wallet signers, or --unsigned-xdr export mode for air-gapped signing. Refuse raw S... seeds on mainnet.

## Acceptance criteria

- [ ] scripts/deploy.sh never passes raw S... secret keys via CLI flags and refuses DEPLOYER_SECRET_KEY on mainnet.
- [ ] Operators can specify a Stellar CLI named/hardware identity or --build-only / unsigned-XDR output mode.
- [ ] gitleaks and shellcheck verify no secret material is printed to logs or deployment JSON artifacts.

## Files

- `scripts/deploy.sh`
- `scripts/testnet-governance-lifecycle.sh`
- `docs/DEPLOYING.md`
