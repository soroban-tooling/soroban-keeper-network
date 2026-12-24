---
title: "docs(testnet): replace placeholder hashes in governance report with real tx records"
labels: [docs, testing, good-first-issue]
epic: E35
wave: 10
depends_on: [1028]
---

## Summary

docs/GOVERNANCE_TESTNET_REPORT.md currently contains synthetic placeholder hashes (such as baseline-set-fee-tx-hash-... and redacted GVVVV... addresses) instead of verifiable testnet transactions. Replace every placeholder with exact on-chain contract IDs, ledger numbers, transaction hashes, and Stellar Expert explorer URLs from the live rehearsal.

## Acceptance criteria

- [ ] Zero synthetic or placeholder hashes, addresses, or explorer URLs remain in docs/GOVERNANCE_TESTNET_REPORT.md
- [ ] Every listed Stellar Expert testnet link resolves to a real confirmed transaction matching the documented phase
- [ ] scripts/check-md-links.py passes with no broken links or formatting errors

## Files

- `docs/GOVERNANCE_TESTNET_REPORT.md`
