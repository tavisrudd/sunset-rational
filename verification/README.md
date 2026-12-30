# Verification of the rational classification

The scripts in this directory reproduce the finite unit-equation reduction and the separate computations for the parameters 153 and 217. Run the following command from the paper directory.

```sh
bash verification/check.sh
```

The check downloads the von Känel–Matschke data file for the first eleven primes from the authors' [S-unit database](https://bmatschke.github.io/solving-classical-diophantine-equations/). Its SHA-256 digest is `c774618a5ff9134393a93bacb04f5f547d2f1172ae192fcc7c52021e812e2390`, and its size is 1,798,328 bytes. The file is distributed by its authors under Creative Commons Attribution-NonCommercial 3.0. An existing local copy can be supplied without network access.

```sh
SUNSET_S_UNIT_INPUT=/absolute/path/to/solutions.txt bash verification/check.sh
```

The check needs Bash, Rust with the standard library, `sha256sum`, `cmp`, `cut`, `wc`, `mktemp`, `choom`, and either `curl` or a local copy of the input. It was run with `rustc 1.100.0` on 64-bit Linux. On that host it took 66.62 seconds and used at most 90,276 KiB of memory. Other environments can require different resources. All enumerations are deterministic and use exact integers. No random seed is used. Temporary files are deleted after each run.

## What the computations check

The input parser verifies 44,641 distinct primitive triples whose entries have prime factors at most 31. Completeness of that list uses von Känel and Matschke, Theorem A. Two independent inversions use different partitions of the threshold labels and reproduce identical sorted candidate sets. They obtain 589,487 nonsquare rational parameters and 673,289 positive rational square roots. These are the complete candidate sets for the corresponding sufficient criteria described in the article. The filter programs use separate representations of the 12-dimensional alternating space and agree on the six parameters left by their tests.

The local computation for 153 verifies the orbit calculation using the Frobenius operator at 89. The local computation for 217 verifies that the stated inertia operators produce a 73-dimensional subspace of the reduced Lie algebra. The two implementations in `nonsquare.rs` and `nonsquare_check.rs` also independently check the bounded rational search encoded in those programs. The reduced Lie algebra calculation is finite arithmetic over the field of two elements. It establishes the recorded rank subject to the connection between those operators and inertia proved in the article.

This package contains the exact generators, independent checks and compact expected output. The source table is obtained separately and pinned by digest. The computations trust the Rust compiler, the integer arithmetic and their mathematical interpretation, together with the cited unit-equation theorem. They do not prove the geometric or comparison theorems used in the article. The checks do not use a formal proof assistant.

## Files and integrity

`units.rs` and `units_check.rs` enumerate the candidate sets. `unit_filter.rs` and `unit_filter_check.rs` apply the independent span criteria. `unit_replay.sh` performs the full unit-equation replay and `unit_results.txt` records its output. `nonsquare.rs` and `nonsquare_check.rs` reproduce the local tests, with `nonsquare.txt` as their expected output. `units.sha256` and `nonsquare.sha256` are the original checksums for those files. `check.sh` runs both replays. `SHA256SUMS` pins all the evidence files and this guide. File sizes are available with `wc -c`.

The manuscript pins the digest of `SHA256SUMS` through its `EvidenceHash` macro. Run the check below from the paper directory after assembling the manuscript.

```sh
python3 verification/check_manuscript.py
```
