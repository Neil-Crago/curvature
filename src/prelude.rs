//! A curated set of the most useful public types for day-to-day crate usage.

#[cfg(feature = "experimental-semantic")]
pub use crate::coherence::CoherencePulse;
pub use crate::core::PathEvaluator;
pub use crate::curvature_signal::{CurvatureSignal, ReconstructionError};
#[cfg(feature = "experimental-semantic")]
pub use crate::entangle::{Coupling, SemanticDomain, SimpleEntangleMap};
pub use crate::gkernel::{GraphKernel, ResonanceEdge, ResonanceNode};
pub use crate::hotspot_detector::{HotspotDetector, HotspotError, PercentileHotspot};
pub use crate::path_evaluator::{PathError, PathMetrics, TrajectoryPath};
#[cfg(feature = "experimental-semantic")]
pub use crate::resonance::{
    BiologicalField, EntangleMap, Gradient, GridField, LawSynthEngine, Position, Resonance,
    ResonanceField,
};
#[cfg(feature = "experimental-semantic")]
pub use crate::sem_eng::{
    EntanglementOverlay, Field, SemanticEngine, Synth, VisualEdge, VisualNode,
};
pub use crate::wavelet::{
    Coefficients, EntropyWeightedFusion, FusionContext, HaarWavelet, ResonanceWeightedFusion,
    Signal, TransformError, WaveletBasis, WaveletDecomposition, WaveletEngine,
    WaveletFusionStrategy, WaveletTransform, WaveletTransformStruct, compute_entropy,
    dual_window_average, haar_transform, moving_average_transform, try_custom_transform,
};
