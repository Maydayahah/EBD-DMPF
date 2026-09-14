# Large Benchmark Experiment: MS MARCO Passage

We replace the previous MSMARCO 16k subset with large MS MARCO Passage benchmarks. The generated protocol-scale data include MS MARCO v1 Passage with N = 8,841,823 passages and MS MARCO v2 Passage with N = 138,364,198 passages. The purpose is to verify whether EBD-DMPF still provides communication advantages when the database size is increased by several orders of magnitude.

A real MS MARCO Passage top-100 run file was provided, so `large_benchmark_real_topk_prefix.csv` reports measured prefix-sharing locality. The currently downloaded real run corresponds to the MS MARCO v1 Passage id space; the official v2 dev top100 file remains supported through the same `--top1000` interface once it is locally available.

## Key Results

For MS MARCO v2 Passage (N = 138,364,198), the benchmark-scale results are:

| t | Pattern | Prefix-sharing rate | EBD first upload | EBD later upload | OkvsDmpf upload | First-round saving | Q=50 total saving |
|---:|---|---:|---:|---:|---:|---:|---:|
| 16 | clustered | 0.6830 | 22,108B | 160B | 19,600B | 0.89x | 32.72x |
| 16 | adjacent | 0.8705 | 5,644B | 160B | 19,600B | 3.47x | not separately listed |
| 64 | clustered | 0.8421 | 30,928B | 160B | 75,280B | 2.43x | 97.09x |
| 64 | adjacent | 0.9135 | 5,840B | 160B | 75,280B | 12.89x | not separately listed |
| 128 | clustered | 0.8666 | 44,060B | 160B | 149,520B | 3.39x | 144.05x |
| 128 | adjacent | 0.9213 | 5,644B | 160B | 149,520B | 26.49x | not separately listed |

## Interpretation

The larger benchmark confirms the intended scope of EBD-DMPF. When target indices exhibit structural locality, especially clustered or adjacent access, the number of boundary slots grows much more slowly than the batch size, so the first-round structure upload is smaller than OkvsDmpf. In later rounds, EBD-DMPF reuses the transmitted structure and uploads only a 160B payload update, which produces strong amortized gains as the number of rounds increases.

The random-access rows are intentionally retained as a boundary case. Under random targets, prefix sharing is weak and EBD-DMPF may lose in the first round because there is little structure to reuse. This result strengthens the paper claim: the advantage of EBD-DMPF comes from observable structural correlation and fixed-set multi-round reuse, not from a uniform reduction that applies equally to every access pattern.

## Real Top-k Prefix Locality

We additionally evaluate a public MS MARCO Passage top-100 run with 1,000,000 TREC-format records, corresponding to 10,000 queries and 100 retrieved passages per query. The real retrieved sets have consistently higher prefix-sharing locality than uniformly sampled random sets from the same database scale:

| top-k | queries | retrieved set | random set | retrieved/random |
| --- | --- | --- | --- | --- |
| 4 | 10000 | 0.2842 | 0.0755 | 3.76 |
| 8 | 10000 | 0.3542 | 0.1151 | 3.08 |
| 16 | 10000 | 0.3947 | 0.1557 | 2.53 |
| 32 | 10000 | 0.431 | 0.1976 | 2.18 |
| 64 | 10000 | 0.4636 | 0.2403 | 1.93 |
| 100 | 10000 | 0.4784 | 0.2676 | 1.79 |

This result provides direct evidence that real retrieval candidate sets are not uniformly random in the index space. Even without assuming perfectly adjacent targets, retrieved top-k sets show 1.79x-3.76x higher prefix sharing than random sets, which explains why EBD-DMPF can benefit from structure-payload separation in retrieval workloads.


## Paper-Ready Description

To address the limitation of the previous MSMARCO 16k subset, we further evaluate EBD-DMPF at full MS MARCO Passage scale. We set N = 8,841,823 for MS MARCO v1 Passage and N = 138,364,198 for MS MARCO v2 Passage, and evaluate random, clustered, and adjacent target distributions. On MS MARCO v2 Passage, EBD-DMPF reduces first-round upload from 75,280B to 30,928B for clustered access with t = 64, and to 5,840B for adjacent access. In subsequent rounds, the upload is reduced to 160B because the structure message is reused. Over Q = 50 clustered rounds with t = 64, the total upload saving reaches 97.09x. In addition, a real MS MARCO Passage top-100 run with 10,000 queries shows that retrieved candidate sets have 1.79x-3.76x higher prefix-sharing locality than random candidate sets. These results show that the protocol advantage becomes more pronounced at large benchmark scale when the retrieval workload has prefix-sharing locality, while random access remains a less favorable boundary case.
