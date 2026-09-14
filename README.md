# EBD-DMPF Experiment Reproduction

This directory contains a self-contained Rust implementation of the EBD-DMPF
backend plus the paper experiment harness.

## What Is Implemented

- A usable EBD-DMPF backend with `setup`, `gen_round`, `eval_share`, and
  `recover`.
- ChaCha20-based pseudorandom generation implemented without external crates.
- Additive secret sharing over 128-bit wrapping blocks.
- EBD sparse batch decompression for boundary-correction labels and values.
- Fixed-set DMPF-style weighted retrieval over two non-colluding servers.
- Serialized answer-share downlink measurement.
- EBD-DMPF communication model with first-round structure upload and
  subsequent-round payload-only upload.
- Target-set generators for random, clustered, and adjacent access patterns.
- Prefix-sharing and boundary-slot measurement.
- Baseline communication models for OkvsDmpf, XorPIR, EBD+BatchCode, and
  EBD+BigState.
- Serialized answer-share downlink validation.
- Reproducible experiment runners for all paper experiments and the reviewer
  response additions.

The implementation is dependency-free Rust and can run offline. It is intended
as a usable research backend and reproducibility artifact for the manuscript.
It has not been externally audited as a production cryptographic library.

## Run

```bash
cargo test
cargo run -- demo
cargo run -- run-all
```

Outputs are written to:

- `data/en/*.csv`
- `data/zh/*.csv`
- `reports/en/experiment_record.md`
- `reports/zh/实验记录.md`

The previous Python reproduction script is kept for convenience:

```bash
python3 experiments/run_all.py
```

## Experiments

- `baseline_sources`: source statement for compared baselines.
- `overall_upload`: upload comparison across database sizes and batch sizes.
- `lan_delay_downlink`: LAN delay table with downlink validation.
- `prefix_sharing`: structural locality and prefix-sharing comparison.
- `real_workload_prefix`: preserved MSMARCO 16k prefix-sharing results.
- `w_sensitivity`: sensitivity of the EBD bandwidth parameter `w`.
- `downlink_validation`: actual serialized answer-share downlink bytes.
- `large_benchmark_protocol_scale`: full MS MARCO Passage-scale protocol
  evaluation with `N = 8,841,823` and `N = 138,364,198`.
- `large_benchmark_multiround`: multi-round amortized upload on full MS MARCO
  Passage scale.
- `break_even`: multi-round WAN amortization and break-even data.
- `candidate_shift`: candidate-set change ratio experiment.
- `ablation`: numerical separation of EBD compression and structure reuse.

## Notes For Paper Writing

For paper writing, report that the baseline schemes were re-implemented in the
same Rust experiment harness following their referenced constructions. If a
future version replaces a baseline with official source code, update
`src/baselines.rs` and the generated `baseline_sources.csv` accordingly.

## Large Benchmark

To replace the smaller MSMARCO 16k subset with a larger benchmark-scale
evaluation, run:

```bash
python3 experiments/large_benchmark_msmarco.py
```

This uses the full MS MARCO Passage corpus sizes `N = 8,841,823` and
`N = 138,364,198` and writes:

- `data/en/large_benchmark_protocol_scale.csv`
- `data/en/large_benchmark_multiround.csv`
- `data/zh/large_benchmark_protocol_scale.csv`
- `data/zh/large_benchmark_multiround.csv`

If you have an official TREC-format top1000/dev run file, compute real top-k
prefix locality with:

```bash
python3 experiments/large_benchmark_msmarco.py --top1000 /path/to/passv2_dev_top100.txt.gz --top1000-benchmark MSMARCO-v2-passage
```

The official MS MARCO v2 dev top100 file is expected to be:

```bash
curl -L -H 'X-Ms-Version: 2019-12-12' \
  -o benchmarks/msmarco-v2/passv2_dev_top100.txt.gz \
  https://msmarco.z22.web.core.windows.net/msmarcoranking/passv2_dev_top100.txt.gz
```

If Azure Blob resets the connection, manually download the file from the MS
MARCO dataset page and rerun the command above with the local path.
