---
title: "test(verifier): add fuzz targets for signature, oracle, and multisig proof decoders"
labels: [contract, security, testing, advanced]
epic: E25
wave: 6
depends_on: [0706, 0709, 0712]
---

## Summary

Add cargo-fuzz targets exercising arbitrary proof byte slices and lengths against SignatureVerifier, OracleVerifier, TargetStateVerifier, and MultisigVerifier. Ensure no arbitrary byte payload can trigger a Rust panic or integer overflow during proof parsing.

## Acceptance criteria

- [ ] Add verifier proof fuzz target in fuzz/fuzz_targets/ and register it in fuzz/Cargo.toml
- [ ] Assert verify() returns bool without panicking on empty, truncated, oversized, or corrupted proofs
- [ ] Run nightly fuzz smoke test for at least 60 seconds with zero crashes

## Files

- `fuzz/Cargo.toml`
- `fuzz/fuzz_targets/verifier_proof_decode.rs`
- `.github/workflows/fuzz-nightly.yml`
