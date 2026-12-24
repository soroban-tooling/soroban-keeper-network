---
title: "security(ops): test SECURITY.md inbound disclosure channel and archive receipt"
labels: [security, docs, good-first-issue]
epic: E36
wave: 10
depends_on: [1024]
---

## Summary

docs/MAINNET_READINESS.md requires verified evidence that the inbound security disclosure channels in SECURITY.md are actively monitored. Send controlled test disclosures through GitHub Private Vulnerability Reporting and security@soroban-keeper.network, verify acknowledgment within the 24-hour SLA, and archive the redacted record.

## Acceptance criteria

- [ ] Both GitHub PVR and security@soroban-keeper.network receive and route test disclosures to designated security responders
- [ ] Acknowledgment response is logged within the 24-hour SLA defined in SECURITY.md
- [ ] Redacted verification record is linked in docs/MAINNET_READINESS.md

## Files

- `SECURITY.md`
- `docs/MAINNET_READINESS.md`
