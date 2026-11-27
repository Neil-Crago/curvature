# Curvature

[![Crates.io](https://img.shields.io/crates/v/curvature.svg?style=flat-square)](https://crates.io/crates/curvature)
[![Docs.rs](https://img.shields.io/docsrs/curvature?style=flat-square)](https://docs.rs/curvature)
[![License](https://img.shields.io/crates/l/curvature.svg?style=flat-square)](https://crates.io/crates/curvature)
[![CI](https://github.com/Neil-Crago/curvature/actions/workflows/rust.yml/badge.svg)](https://github.com/Neil-Crago/curvature/actions/workflows/rust.yml)

`curvature` is a small Rust toolkit for exploring sparse or noisy numeric
signals. Its stable core provides validated interpolation, multilevel Haar
smoothing, percentile hotspot detection, basic spectral estimates, and
curvature-driven trajectory metrics.

## Quick start

```rust
use curvature::{
    CurvatureSignal, PercentileHotspot, TrajectoryPath, WaveletTransformStruct,
};

fn analyze() -> Result<(), Box<dyn std::error::Error>> {
    let samples = CurvatureSignal {
        positions: vec![0.0, 1.0, 2.0, 3.0, 4.0],
        values: vec![1.0, 1.5, 0.8, 2.0, 1.2],
    };

    let reconstructed = samples.try_reconstruct(10)?;
    let smoothed = WaveletTransformStruct {
        levels: 2,
        threshold: 0.1,
    }
    .try_smooth(&reconstructed)?;
    let hotspots = PercentileHotspot { percentile: 80.0 }.try_detect(&smoothed)?;
    let path = TrajectoryPath { dz_dt: 0.0 }.try_evaluate(&smoothed, 0.01)?;

    assert_eq!(smoothed.len(), reconstructed.len());
    println!("hotspots: {hotspots:?}, path length: {:.3}", path.length);
    Ok(())
}
```

The `try_*` methods report invalid lengths, ordering, percentiles, thresholds,
and non-finite samples with typed errors. Compatibility wrappers such as
`smooth` and `reconstruct` remain available, but validated entry points are
recommended for application code.

## Stable and experimental APIs

The default build contains the numeric signal API and graph primitives, with no
runtime dependencies. Experimental semantic, resonance, and belief-fusion
abstractions are available behind a feature flag:

```toml
[dependencies]
curvature = { version = "0.2", features = ["experimental-semantic"] }
```

Experimental APIs may change more frequently and are not part of the stable
default prelude.

## Notes on transforms

- `haar_transform` is a one-level normalized Haar transform.
- `HaarWavelet` provides an exact reversible even-length transform.
- `moving_average_transform` and `dual_window_average` are explicitly named
  filters, not substitutes for Daubechies or biorthogonal wavelets.
- Older `daubechies_transform` and `biorthogonal_transform` names remain as
  deprecated compatibility aliases.
- Frequency estimates use a direct DFT and require uniformly spaced positions.
  Irregular-sample spectral analysis should use a dedicated Lomb-Scargle
  implementation.

## Run the example

```sh
cargo run --example denoise_and_detect
```

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT License](LICENSE-MIT), at your option.
