#![warn(missing_docs)]

//! Curvature is a research-oriented Rust library for sparse-signal analysis,
//! wavelet-based smoothing, resonance fields, and curvature estimation.
//!
//! The crate is designed for experimentation with noisy or irregular data where
//! a robust signal-first workflow is more useful than a single hardcoded model.
//! It includes primitives for reconstructing curvature signals, applying
//! reversible Haar transforms, smoothing signals, detecting hotspots, and
//! evaluating trajectories.
//!
//! Experimental resonance and belief-fusion integrations require the
//! `experimental-semantic` feature.
//!
//! # Example
//!
//! ```rust
//! use curvature::{CurvatureSignal, PercentileHotspot, TrajectoryPath};
//!
//! let signal = CurvatureSignal {
//!     positions: vec![0.0, 0.2, 0.5, 0.7, 1.0],
//!     values: vec![1.0, 1.5, 0.8, 2.0, 1.2],
//! };
//!
//! let reconstructed = signal.try_reconstruct(10)?;
//! let detector = PercentileHotspot { percentile: 80.0 };
//! let hotspots = detector.try_detect(&reconstructed)?;
//! let path = TrajectoryPath { dz_dt: 0.1 };
//! let metrics = path.try_evaluate(&reconstructed, 0.01)?;
//!
//! assert!(!hotspots.is_empty() || metrics.length >= 0.0);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

/// Coherence pulse primitives.
#[cfg(feature = "experimental-semantic")]
pub mod coherence;
/// Core evaluation traits.
pub mod core;
/// Curvature signal reconstruction utilities.
pub mod curvature_signal;
/// Semantic entanglement primitives and coupling maps.
#[cfg(feature = "experimental-semantic")]
pub mod entangle;
/// Graph kernel structures for resonance-like connectivity.
pub mod gkernel;
/// Hotspot detection and thresholding utilities.
pub mod hotspot_detector;
/// Trajectory and path evaluation metrics.
pub mod path_evaluator;
/// Curated, user-facing types for day-to-day usage.
pub mod prelude;
/// Resonance-field and field-propagation abstractions.
#[cfg(feature = "experimental-semantic")]
pub mod resonance;
/// Semantic-engine overlays and synthetic field representations.
#[cfg(feature = "experimental-semantic")]
pub mod sem_eng;
/// Wavelet transforms, fusion strategies, and entropy helpers.
pub mod wavelet;

pub use prelude::*;
