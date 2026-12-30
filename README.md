# The Rational Exceptional Fibres of the Binary Five-Edge Sunset Pencil

[![DOI](https://img.shields.io/badge/DOI-10.5281%2Fzenodo.25811287-blue.svg)](https://doi.org/10.5281/zenodo.25811287) · Originally published 2026-12-30 ([10.5281/zenodo.25811288](https://doi.org/10.5281/zenodo.25811288))

Tavis Rudd · December 2026

[Paper](https://tavisrudd.github.io/sunset-rational/sunset-rational.pdf) · [Source](sunset-rational.tex) · [Verification](verification/README.md)

We prove that the dyadic Galois image on the full third cohomology of the five-edge sunset pencil with masses 1, 2, 4, 8, 16 is open in $\mathrm{GSp}_{12}(\mathbf{Q}_2)$ at every smooth rational parameter except 4, 16, 64, 256. At these four parameters an elliptic curve contributes a two-dimensional summand. We label vanishing cycles by signed sums of the masses and use their intersections to turn failure of an inertia test into a finite set of rational unit equations. The proof is computer-assisted and imposes no height bound on the parameter.

## Overview

The four exceptions occur when two coefficients coincide. Could the image also drop when all six coefficients are distinct? A prime at which the parameter meets a threshold gives a way to detect a vanishing cycle. The intersections among these cycles turn the question into one about integers with restricted prime factors.

The finite calculation leaves six parameters. At 153, Frobenius at 89 completes a spanning set. At 217, no odd prime isolates a threshold, but combining several inertia actions gives the full symplectic Lie algebra. The other four parameters have elliptic summands. A separate Hodge corollary assumes the fixed line comparison theorem cited in the paper.

## Build

Use `make manuscript` for the PDF and `make check` for a byte comparison and the evidence replay. The manuscript build uses the pinned Nix environment. See the [verification guide](verification/README.md) for the Rust toolchain and offline input option.

## AI assistance

This project was developed with extensive assistance from OpenAI Codex and
Anthropic Claude. Under the author's direction, the systems assisted with
proof exploration, literature research, exact computation, verification,
and manuscript drafting and revision. The author checked the resulting
arguments, computations, code, and cited sources, reviewed and edited all
AI-assisted material, and assumes responsibility for all content.

## Citation

Tavis Rudd, *The Rational Exceptional Fibres of the Binary Five-Edge Sunset Pencil*, preprint, December 2026, DOI [10.5281/zenodo.25811287](https://doi.org/10.5281/zenodo.25811287).

## License

Creative Commons Attribution 4.0 International. [License text](LICENSE)
