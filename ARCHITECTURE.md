# Rust Backend Architecture

## Modules

- `src/crypto.rs`: dependency-free ChaCha20 PRG, PRF helpers, and additive
  share generation.
- `src/field.rs`: 128-bit wrapping block arithmetic used as the plaintext
  domain for weighted retrieval.
- `src/ebd.rs`: encoded batch decompression message for sparse boundary labels.
- `src/dmpf.rs`: EBD-DMPF client setup, per-round payload sharing, server
  evaluation, and client reconstruction.
- `src/workload.rs`: synthetic target-set generation and prefix-sharing
  measurement.
- `src/baselines.rs`: communication models for OkvsDmpf, XorPIR,
  EBD+BatchCode, and EBD+BigState.
- `src/experiments.rs`: Rust CSV generation for all paper experiments.
- `src/main.rs`: CLI entry point.

## Protocol Flow

1. `EbdDmpf::setup(n, targets)` creates reusable structure state and two server
   keys for a fixed candidate set.
2. `EbdDmpf::gen_round(state, weights, round)` creates fresh additive payload
   shares for one weighted retrieval round.
3. `EbdDmpf::eval_share(key, query, database)` lets each server evaluate its
   local share and return one answer share.
4. `EbdDmpf::recover([y0, y1])` reconstructs the weighted retrieval result.

## Commands

```bash
cargo test
cargo run -- demo
cargo run -- run-all
```
