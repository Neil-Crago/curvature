/// Represents curvature signals and provides methods for reconstruction
/// and frequency estimation.
#[derive(Debug, Clone, PartialEq)]
pub struct CurvatureSignal {
    /// Sample positions (e.g., time or spatial domain)
    pub positions: Vec<f64>,

    /// Raw curvature values at sampled positions
    pub values: Vec<f64>,
}

/// Errors produced while validating or reconstructing sampled curvature data.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReconstructionError {
    /// Positions and values have different lengths.
    LengthMismatch {
        /// Number of supplied positions.
        positions: usize,
        /// Number of supplied values.
        values: usize,
    },
    /// At least two samples are required for interpolation.
    TooFewSamples,
    /// Sample positions must be finite and strictly increasing.
    InvalidPosition,
    /// Sample values must be finite.
    InvalidValue,
    /// Frequency estimation requires uniformly spaced sample positions.
    NonUniformSampling,
    /// The requested number of samples per segment is invalid.
    InvalidResolution,
}

impl std::fmt::Display for ReconstructionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::LengthMismatch { positions, values } => {
                write!(
                    f,
                    "position and value lengths differ ({positions} and {values})"
                )
            }
            Self::TooFewSamples => write!(f, "at least two samples are required"),
            Self::InvalidPosition => {
                write!(f, "positions must be finite and strictly increasing")
            }
            Self::InvalidValue => write!(f, "sample values must be finite"),
            Self::NonUniformSampling => {
                write!(
                    f,
                    "frequency estimation requires uniformly spaced positions"
                )
            }
            Self::InvalidResolution => write!(f, "samples per segment must be at least one"),
        }
    }
}

impl std::error::Error for ReconstructionError {}

impl CurvatureSignal {
    /// Reconstruct with ten samples per segment.
    ///
    /// Invalid input yields an empty vector for compatibility. Prefer
    /// [`CurvatureSignal::try_reconstruct`] when errors need to be handled.
    pub fn reconstruct(&self) -> Vec<f64> {
        self.try_reconstruct(10).unwrap_or_default()
    }

    /// Reconstruct a signal by linear interpolation between each sample pair.
    ///
    /// The final original sample is included.
    pub fn try_reconstruct(
        &self,
        samples_per_segment: usize,
    ) -> Result<Vec<f64>, ReconstructionError> {
        if self.positions.len() != self.values.len() {
            return Err(ReconstructionError::LengthMismatch {
                positions: self.positions.len(),
                values: self.values.len(),
            });
        }
        if self.positions.len() < 2 {
            return Err(ReconstructionError::TooFewSamples);
        }
        if samples_per_segment == 0 {
            return Err(ReconstructionError::InvalidResolution);
        }
        if self.positions.iter().any(|position| !position.is_finite())
            || self
                .positions
                .windows(2)
                .any(|window| window[1] <= window[0])
        {
            return Err(ReconstructionError::InvalidPosition);
        }
        if self.values.iter().any(|value| !value.is_finite()) {
            return Err(ReconstructionError::InvalidValue);
        }

        let mut reconstructed =
            Vec::with_capacity((self.positions.len() - 1) * samples_per_segment + 1);
        for i in 0..self.positions.len() - 1 {
            let y0 = self.values[i];
            let y1 = self.values[i + 1];

            for j in 0..samples_per_segment {
                let t = j as f64 / samples_per_segment as f64;
                reconstructed.push(y0 + t * (y1 - y0));
            }
        }
        reconstructed.extend(self.values.last().copied());

        Ok(reconstructed)
    }

    /// Estimate frequency powers from a direct DFT after linear resampling.
    ///
    /// The returned values correspond to the positive DFT bins and preserve
    /// their order. This exploratory method is not a Lomb-Scargle
    /// periodogram and should not be used for highly irregular sampling.
    pub fn try_estimate_frequencies(
        &self,
        samples_per_segment: usize,
    ) -> Result<Vec<(f64, f64)>, ReconstructionError> {
        let signal = self.try_reconstruct(samples_per_segment)?;
        let nominal_spacing = self.positions[1] - self.positions[0];
        let tolerance = nominal_spacing.max(1.0) * 1e-10;
        if self
            .positions
            .windows(2)
            .any(|pair| (pair[1] - pair[0] - nominal_spacing).abs() > tolerance)
        {
            return Err(ReconstructionError::NonUniformSampling);
        }
        let len = signal.len();
        let sample_spacing = nominal_spacing / samples_per_segment as f64;
        let mean = signal.iter().sum::<f64>() / len as f64;
        let mut frequencies = Vec::with_capacity(len / 2);

        for bin in 1..=len / 2 {
            let mut real = 0.0;
            let mut imaginary = 0.0;
            for (index, value) in signal.iter().enumerate() {
                let angle = std::f64::consts::TAU * bin as f64 * index as f64 / len as f64;
                let centered = value - mean;
                real += centered * angle.cos();
                imaginary -= centered * angle.sin();
            }
            frequencies.push((
                bin as f64 / (len as f64 * sample_spacing),
                real.mul_add(real, imaginary * imaginary),
            ));
        }

        Ok(frequencies)
    }

    /// Deprecated compatibility wrapper that returns positive-bin powers.
    #[deprecated(note = "use try_estimate_frequencies for validated frequency/power pairs")]
    pub fn estimate_frequencies(&self) -> Vec<f64> {
        self.try_estimate_frequencies(10)
            .unwrap_or_default()
            .into_iter()
            .map(|(_, power)| power)
            .collect()
    }
}
