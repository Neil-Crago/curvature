//! Wavelet transform and fusion module.
//! Provides traits and implementations for wavelet decomposition,
//! reconstruction, and fusion strategies.

/// Compute one normalized Haar level, preserving an odd trailing sample.
pub fn haar_transform(signal: &[f64]) -> Vec<f64> {
    let mut approximation = Vec::with_capacity(signal.len().div_ceil(2));
    let mut detail = Vec::with_capacity(signal.len() / 2);
    let scale = std::f64::consts::FRAC_1_SQRT_2;

    let (pairs, remainder) = signal.as_chunks::<2>();
    for pair in pairs {
        approximation.push((pair[0] + pair[1]) * scale);
        detail.push((pair[0] - pair[1]) * scale);
    }
    if let Some(last) = remainder.first() {
        approximation.push(*last);
    }
    approximation.extend(detail);
    approximation
}

/// A WaveletTransform must satisfy:
/// - Reversibility: reconstruct(decompose(s)) ≈ s
/// - Energy preservation: sum of squares of approximation + detail ≈ original signal energy
/// - Orthogonality: inner product of different wavelet functions is zero
///   Unified interface for wavelet transforms.
pub trait WaveletTransform {
    /// Signal type accepted by the transform.
    type Signal;
    /// Coefficient container returned by the transform.
    type Coefficients;
    /// Error type raised when transform invalidation occurs.
    type Error;

    /// Decompose a signal into coefficients.
    fn decompose(signal: &Self::Signal) -> Result<Self::Coefficients, Self::Error>;
    /// Reconstruct a signal from wavelet coefficients.
    fn reconstruct(coeffs: &Self::Coefficients) -> Result<Self::Signal, Self::Error>;
}

/// A simple signal wrapper around a vector of sample values.
#[derive(Debug, Clone, PartialEq)]
pub struct Signal(Vec<f64>);

impl Signal {
    /// Wrap sample values in a transform signal.
    pub fn new(values: Vec<f64>) -> Self {
        Self(values)
    }

    /// Borrow the sample values.
    pub fn as_slice(&self) -> &[f64] {
        &self.0
    }

    /// Consume the wrapper and return its sample values.
    pub fn into_vec(self) -> Vec<f64> {
        self.0
    }
}

impl From<Vec<f64>> for Signal {
    fn from(values: Vec<f64>) -> Self {
        Self::new(values)
    }
}

/// Haar coefficients split into approximation and detail terms.
#[derive(Debug, Clone, PartialEq)]
pub struct Coefficients {
    /// Approximation coefficients.
    pub approximation: Vec<f64>,
    /// Detail coefficients.
    pub detail: Vec<f64>,
}

/// Failures returned by transform operations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TransformError {
    /// Signal length is incompatible with the transform.
    InvalidLength,
    /// Reconstruction could not be completed.
    ReconstructionFailed,
    /// A smoothing threshold is non-finite or negative.
    InvalidThreshold,
    /// A transform sample is non-finite.
    InvalidSample,
    /// A custom transform name is not registered.
    UnknownCustomTransform(String),
}

impl std::fmt::Display for TransformError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidLength => write!(f, "signal length is incompatible with this transform"),
            Self::ReconstructionFailed => {
                write!(f, "coefficients cannot be reconstructed as a signal")
            }
            Self::InvalidThreshold => {
                write!(f, "smoothing threshold must be finite and non-negative")
            }
            Self::InvalidSample => write!(f, "transform samples must be finite"),
            Self::UnknownCustomTransform(name) => {
                write!(f, "unknown custom transform {name:?}")
            }
        }
    }
}

impl std::error::Error for TransformError {}

/// Haar wavelet implementation.
pub struct HaarWavelet;

impl WaveletTransform for HaarWavelet {
    type Signal = Signal;
    type Coefficients = Coefficients;
    type Error = TransformError;

    fn decompose(signal: &Self::Signal) -> Result<Self::Coefficients, Self::Error> {
        let data = &signal.0;
        if data.len() % 2 != 0 {
            return Err(TransformError::InvalidLength);
        }

        let mut approximation = Vec::new();
        let mut detail = Vec::new();

        for i in (0..data.len()).step_by(2) {
            let a = (data[i] + data[i + 1]) / 2.0;
            let d = (data[i] - data[i + 1]) / 2.0;
            approximation.push(a);
            detail.push(d);
        }

        Ok(Coefficients {
            approximation,
            detail,
        })
    }

    fn reconstruct(coeffs: &Self::Coefficients) -> Result<Self::Signal, Self::Error> {
        let mut signal = Vec::new();
        if coeffs.approximation.len() != coeffs.detail.len() {
            return Err(TransformError::ReconstructionFailed);
        }

        for (a, d) in coeffs.approximation.iter().zip(&coeffs.detail) {
            signal.push(a + d);
            signal.push(a - d);
        }

        Ok(Signal(signal))
    }
}

/// Represents the wavelet basis used for decomposition and reconstruction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WaveletBasis {
    /// Standard Haar basis.
    Haar,
    /// Historical filter selection name with the given moving-average order.
    ///
    /// This does not implement the Daubechies wavelet family.
    Daubechies(u8),
    /// Historical filter selection name using analysis and synthesis windows.
    ///
    /// This does not implement a biorthogonal wavelet family.
    Biorthogonal(u8, u8),
    /// User-defined or experimental basis name.
    Custom(String),
}

/// Trait for fusing wavelet coefficients from multiple bases.
pub trait WaveletFusionStrategy {
    /// Fuse multiple wavelet decompositions into a unified representation.
    fn fuse(
        decompositions: &[WaveletDecomposition],
        context: &FusionContext,
    ) -> WaveletDecomposition;

    /// Optionally score each basis for its semantic fit.
    fn score_basis(basis: &WaveletBasis, signal: &[f64], context: &FusionContext) -> f64;
}

/// Contextual metadata for wavelet fusion.
#[derive(Debug, Clone)]
pub struct FusionContext {
    /// Entropy of the domain or signal.
    pub domain_entropy: f64,
    /// Optional resonance profile used as a weighting signal.
    pub resonance_profile: Option<Vec<f64>>,
    /// Tags describing the semantic domain.
    pub semantic_tags: Vec<String>,
    /// Optional local coherence map for the signal.
    pub coherence_map: Option<Vec<f64>>,
    /// Optional curvature profile used in semantic scoring.
    pub curvature_profile: Option<Vec<f64>>,
    /// Optional domain label such as "biological" or "quantum".
    pub domain_label: Option<String>,
}

// Implement Default for FusionContext
impl Default for FusionContext {
    fn default() -> Self {
        FusionContext {
            domain_entropy: 0.0,
            resonance_profile: None,
            semantic_tags: Vec::new(),
            coherence_map: None,
            curvature_profile: None,
            domain_label: None,
        }
    }
}
/// Fuses decompositions by inversely weighting each coefficient set by entropy.
pub struct EntropyWeightedFusion;

impl WaveletFusionStrategy for EntropyWeightedFusion {
    fn fuse(
        decompositions: &[WaveletDecomposition],
        _context: &FusionContext,
    ) -> WaveletDecomposition {
        if decompositions.is_empty() {
            return WaveletDecomposition {
                basis: WaveletBasis::Custom("EntropyFused".into()),
                coefficients: Vec::new(),
                level: 0,
            };
        }

        let target_len = decompositions
            .iter()
            .map(|decomp| decomp.coefficients.len())
            .max()
            .unwrap_or(0);
        let mut total_weight = vec![0.0; target_len];
        let mut fused_coeffs = vec![0.0; target_len];

        for decomp in decompositions {
            let entropy = compute_entropy(&decomp.coefficients);
            let weight = if entropy > 0.0 && entropy.is_finite() {
                1.0 / entropy
            } else {
                1.0
            };

            for (i, coeff) in decomp.coefficients.iter().enumerate() {
                fused_coeffs[i] += coeff * weight;
                total_weight[i] += weight;
            }
        }

        for (coeff, weight) in fused_coeffs.iter_mut().zip(total_weight.iter()) {
            if *weight > 0.0 {
                *coeff /= *weight;
            } else {
                *coeff = 0.0;
            }
        }

        let level = decompositions
            .iter()
            .map(|decomp| decomp.level)
            .max()
            .unwrap_or(0);

        WaveletDecomposition {
            basis: WaveletBasis::Custom("EntropyFused".into()),
            coefficients: fused_coeffs,
            level,
        }
    }

    fn score_basis(basis: &WaveletBasis, signal: &[f64], _context: &FusionContext) -> f64 {
        let coeffs = match basis {
            WaveletBasis::Haar => haar_transform(signal),
            WaveletBasis::Daubechies(order) => moving_average_transform(signal, *order),
            WaveletBasis::Biorthogonal(a, s) => dual_window_average(signal, *a, *s),
            WaveletBasis::Custom(name) => custom_transform(signal, name),
        };
        let entropy = compute_entropy(&coeffs);
        1.0 / (entropy + 1e-6)
    }
}

/// Compute an entropy-like score for a coefficient vector.
pub fn compute_entropy(coeffs: &[f64]) -> f64 {
    if coeffs.is_empty() {
        return 0.0;
    }

    let norm: f64 = coeffs.iter().map(|c| c.abs()).sum();
    if !norm.is_finite() || norm <= 0.0 {
        return 0.0;
    }

    coeffs
        .iter()
        .map(|c| {
            let p = c.abs() / norm;
            if p > 0.0 && p.is_finite() {
                -p * p.log2()
            } else {
                0.0
            }
        })
        .sum()
}

/// Apply a centered moving average with the requested window order.
pub fn moving_average_transform(signal: &[f64], order: u8) -> Vec<f64> {
    let window = order.max(2) as usize;
    let mut coeffs = Vec::new();

    for slice in signal.windows(window) {
        let weight = 1.0 / window as f64;
        let avg = slice.iter().map(|x| x * weight).sum::<f64>();
        coeffs.push(avg);
    }

    coeffs
}

/// Compatibility alias for the historical, moving-average transform name.
#[deprecated(note = "this is a moving average; use moving_average_transform")]
pub fn daubechies_transform(signal: &[f64], order: u8) -> Vec<f64> {
    moving_average_transform(signal, order)
}

/// Apply a paired analysis/synthesis moving-average filter.
pub fn dual_window_average(signal: &[f64], a: u8, s: u8) -> Vec<f64> {
    let analysis_window = a.max(2) as usize;
    let synthesis_window = s.max(2) as usize;
    let mut coeffs = Vec::new();

    for i in 0..(signal.len().saturating_sub(analysis_window)) {
        let slice = &signal[i..i + analysis_window];
        let analysis = slice.iter().sum::<f64>() / analysis_window as f64;

        let synth_start = i.saturating_sub(synthesis_window / 2);
        let synth_end = (synth_start + synthesis_window).min(signal.len());
        let synth_slice = &signal[synth_start..synth_end];
        let synthesis = synth_slice.iter().sum::<f64>() / synthesis_window as f64;

        coeffs.push((analysis + synthesis) / 2.0);
    }

    coeffs
}

/// Compatibility alias for the historical dual-window filter name.
#[deprecated(note = "this is not a biorthogonal wavelet; use dual_window_average")]
pub fn biorthogonal_transform(signal: &[f64], a: u8, s: u8) -> Vec<f64> {
    dual_window_average(signal, a, s)
}

/// Apply a registered experimental transform, returning an error when absent.
pub fn try_custom_transform(signal: &[f64], name: &str) -> Result<Vec<f64>, TransformError> {
    match name {
        "identity" => Ok(signal.to_vec()),
        "reverse" => Ok(signal.iter().rev().cloned().collect()),
        "pulse" => Ok(signal.iter().map(|x| x.sin() * x).collect()),
        _ => Err(TransformError::UnknownCustomTransform(name.to_owned())),
    }
}

/// Compatibility wrapper for custom transforms.
///
/// Prefer [`try_custom_transform`] so unknown names are reported.
pub fn custom_transform(signal: &[f64], name: &str) -> Vec<f64> {
    try_custom_transform(signal, name).unwrap_or_default()
}

/// Fuses decompositions using a resonance-weighted coefficient average.
pub struct ResonanceWeightedFusion;

impl WaveletFusionStrategy for ResonanceWeightedFusion {
    fn fuse(
        decompositions: &[WaveletDecomposition],
        context: &FusionContext,
    ) -> WaveletDecomposition {
        if decompositions.is_empty() {
            return WaveletDecomposition {
                basis: WaveletBasis::Custom("ResonanceFused".into()),
                coefficients: Vec::new(),
                level: 0,
            };
        }

        let resonance = context.resonance_profile.as_ref();
        let len = decompositions
            .iter()
            .map(|decomp| decomp.coefficients.len())
            .max()
            .unwrap_or(0);
        let mut fused = vec![0.0; len];
        let mut total_weight = vec![0.0; len];

        for decomp in decompositions {
            for i in 0..len {
                let coeff = decomp.coefficients.get(i).copied().unwrap_or(0.0);
                let r = resonance.and_then(|rp| rp.get(i)).copied().unwrap_or(1.0);
                fused[i] += coeff * r;
                total_weight[i] += r;
            }
        }

        for i in 0..len {
            fused[i] = if total_weight[i].abs() > 1e-12 {
                fused[i] / total_weight[i]
            } else {
                0.0
            };
        }

        let level = decompositions
            .iter()
            .map(|decomp| decomp.level)
            .max()
            .unwrap_or(0);

        WaveletDecomposition {
            basis: WaveletBasis::Custom("ResonanceFused".into()),
            coefficients: fused,
            level,
        }
    }

    fn score_basis(basis: &WaveletBasis, signal: &[f64], context: &FusionContext) -> f64 {
        let coeffs = match basis {
            WaveletBasis::Haar => haar_transform(signal),
            WaveletBasis::Daubechies(order) => moving_average_transform(signal, *order),
            WaveletBasis::Biorthogonal(a, s) => dual_window_average(signal, *a, *s),
            WaveletBasis::Custom(name) => custom_transform(signal, name),
        };
        let resonance = context.resonance_profile.as_ref();
        coeffs
            .iter()
            .enumerate()
            .map(|(i, c)| {
                let r = resonance
                    .and_then(|profile| profile.get(i))
                    .copied()
                    .unwrap_or(1.0);
                r * c.abs()
            })
            .sum::<f64>()
    }
}

/// Engine used to decompose, score, and fuse signals across multiple wavelet bases.
pub struct WaveletEngine<F: WaveletFusionStrategy> {
    /// Set of wavelet bases used for decomposition.
    pub basis_set: Vec<WaveletBasis>,
    /// Strategy used to fuse coefficient sets.
    pub fusion_strategy: F,
}

impl<F: WaveletFusionStrategy> WaveletEngine<F> {
    /// Construct a new engine configured with a basis set and fusion strategy.
    pub fn new(basis_set: Vec<WaveletBasis>, fusion_strategy: F) -> Self {
        Self {
            basis_set,
            fusion_strategy,
        }
    }

    /// Decompose a signal using all bases in the set.
    pub fn decompose_all(&self, signal: &[f64], level: usize) -> Vec<WaveletDecomposition> {
        self.try_decompose_all(signal, level).unwrap_or_default()
    }

    /// Decompose a signal, reporting unknown custom transform names.
    pub fn try_decompose_all(
        &self,
        signal: &[f64],
        level: usize,
    ) -> Result<Vec<WaveletDecomposition>, TransformError> {
        self.basis_set
            .iter()
            .map(|basis| -> Result<WaveletDecomposition, TransformError> {
                let coeffs = match basis {
                    WaveletBasis::Haar => haar_transform(signal),
                    WaveletBasis::Daubechies(order) => moving_average_transform(signal, *order),
                    WaveletBasis::Biorthogonal(a, s) => dual_window_average(signal, *a, *s),
                    WaveletBasis::Custom(name) => try_custom_transform(signal, name)?,
                };
                Ok(WaveletDecomposition {
                    basis: basis.clone(),
                    coefficients: coeffs,
                    level,
                })
            })
            .collect()
    }

    /// Fuse decompositions using the selected strategy.
    pub fn fuse(
        &self,
        signal: &[f64],
        context: &FusionContext,
        level: usize,
    ) -> WaveletDecomposition {
        let decompositions = self.decompose_all(signal, level);
        F::fuse(&decompositions, context)
    }

    /// Decompose and fuse a signal, reporting unknown custom transform names.
    pub fn try_fuse(
        &self,
        signal: &[f64],
        context: &FusionContext,
        level: usize,
    ) -> Result<WaveletDecomposition, TransformError> {
        let decompositions = self.try_decompose_all(signal, level)?;
        Ok(F::fuse(&decompositions, context))
    }

    /// Score each basis for semantic fit.
    pub fn score_bases(&self, signal: &[f64], context: &FusionContext) -> Vec<(WaveletBasis, f64)> {
        self.basis_set
            .iter()
            .map(|basis| {
                let score = F::score_basis(basis, signal, context);
                (basis.clone(), score)
            })
            .collect()
    }
}

/// Holds wavelet coefficients and metadata.
pub struct WaveletDecomposition {
    /// Wavelet basis used to create the coefficients.
    pub basis: WaveletBasis,
    /// Raw decomposition coefficients.
    pub coefficients: Vec<f64>,
    /// Decomposition level.
    pub level: usize,
}

/// A simple smoothing transform built from repeated pairwise averaging and thresholding.
#[derive(Debug, Clone)]
pub struct WaveletTransformStruct {
    /// Number of smoothing passes to apply.
    pub levels: usize,
    /// Threshold used to zero small differences.
    pub threshold: f64,
}

impl WaveletTransformStruct {
    /// Smooth a signal, returning the original samples when input is invalid.
    ///
    /// Prefer [`WaveletTransformStruct::try_smooth`] for explicit validation.
    pub fn smooth(&self, signal: &[f64]) -> Vec<f64> {
        self.try_smooth(signal).unwrap_or_else(|_| signal.to_vec())
    }

    /// Smooth a signal by repeatedly averaging pairs and thresholding residual detail.
    pub fn try_smooth(&self, signal: &[f64]) -> Result<Vec<f64>, TransformError> {
        if !self.threshold.is_finite() || self.threshold < 0.0 {
            return Err(TransformError::InvalidThreshold);
        }
        if signal.iter().any(|sample| !sample.is_finite()) {
            return Err(TransformError::InvalidSample);
        }

        let mut current = signal.to_vec();
        let mut detail_levels = Vec::with_capacity(self.levels);

        for _ in 0..self.levels {
            if current.is_empty() {
                break;
            }

            let mut approximation = Vec::with_capacity(current.len().div_ceil(2));
            let mut detail = Vec::with_capacity(current.len() / 2);
            let (pairs, remainder) = current.as_chunks::<2>();
            for pair in pairs {
                let avg = (pair[0] + pair[1]) / 2.0;
                let difference = (pair[0] - pair[1]) / 2.0;
                approximation.push(avg);
                detail.push(if difference.abs() >= self.threshold {
                    difference
                } else {
                    0.0
                });
            }
            if let Some(trailing) = remainder.first() {
                approximation.push(*trailing);
            }

            current = approximation;
            detail_levels.push(detail);
        }

        for detail in detail_levels.into_iter().rev() {
            let mut reconstructed = Vec::with_capacity(current.len() + detail.len());
            let detail_len = detail.len();
            for (approximation, difference) in current[..detail_len].iter().zip(detail) {
                reconstructed.push(approximation + difference);
                reconstructed.push(approximation - difference);
            }
            if current.len() > detail_len {
                reconstructed.extend_from_slice(&current[detail_len..]);
            }
            current = reconstructed;
        }

        Ok(current)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_fusion_input_is_safe() {
        let context = FusionContext::default();
        let fused = EntropyWeightedFusion::fuse(&[], &context);

        assert!(fused.coefficients.is_empty());
        assert_eq!(fused.level, 0);
    }

    #[test]
    fn zero_energy_signal_has_zero_entropy() {
        assert_eq!(compute_entropy(&[]), 0.0);
        assert_eq!(compute_entropy(&[0.0, 0.0, 0.0]), 0.0);
    }
}
