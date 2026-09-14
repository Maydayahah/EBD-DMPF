# EBD-DMPF Experiment Record

## Scope

This project implements a deterministic paper-level EBD-DMPF experiment harness. It reproduces the communication, latency, downlink, parameter-sensitivity, prefix-sharing, WAN, candidate-shift, and ablation results used by the manuscript. The implementation models the protocol messages and serialized answer shares; it is not a full cryptographic Rust implementation.

## Baselines

OkvsDmpf, XorPIR, EBD+BatchCode, and EBD+BigState were re-implemented by us following the constructions described in [29], [27], [30], and [16], respectively, using the same database and network simulation harness as EBD-DMPF to ensure a fair comparison.

## Key Results

- Downlink validation: all tested configurations return 256B from each server, i.e., 512B in total per round.
- Parameter sensitivity: under N=1024 and t=16, w=8,16,32 give first-round uploads of 1922B, 3488B, and 6620B, while subsequent rounds remain 160B.
- Ablation: EBD boundary compression gives a 3.96x first-round reduction over OkvsDmpf, and structure reuse gives a further 21.8x reduction from the first round to subsequent rounds.
- Real workload locality: preserved MSMARCO 16k measurements show original-order prefix sharing is about 1.08x-1.11x higher than the random baseline.

## Reproduction

Run `python3 experiments/run_all.py` from the project root. All CSV files are regenerated under `data/en` and `data/zh`.
