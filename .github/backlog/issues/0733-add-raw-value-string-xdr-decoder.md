---
title: "feat(indexer): add RawValue::String variant and ScVal::String XDR decoding in rpc.rs"
labels: [indexer, enhancement, good-first-issue]
epic: E26
wave: 7
depends_on: []
---

## Summary

Extend RawValue and decode_scval in indexer/src/rpc.rs to decode ScVal::String alongside Symbol, Address, Bytes, and integers. As noted in indexer/src/ingest/parse.rs, the lack of a string variant blocks decoding contract events carrying string fields or action tags.

## Acceptance criteria

- [ ] Add RawValue::String(String) to RawValue enum and decode ScVal::String(ScString) in decode_scval
- [ ] Add string_at helper in indexer/src/ingest/parse.rs and unit tests covering valid UTF-8 and non-UTF-8 string decoding

## Files

- `indexer/src/rpc.rs`
- `indexer/src/ingest/parse.rs`
