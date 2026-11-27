/// Hotspot detection module for curvature signals.
/// Defines traits and implementations for identifying hotspots
/// in curvature data.
/// Detects signal indices whose values are above a percentile threshold.
pub trait HotspotDetector {
    /// Return the indices of the most significant hotspots in a signal.
    fn detect(&self, signal: &[f64]) -> Vec<usize>;
}

/// Errors produced by hotspot detection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HotspotError {
    /// The percentile is non-finite or outside the range 0 to 100.
    InvalidPercentile,
    /// At least one signal sample is non-finite.
    NonFiniteSample,
}

impl std::fmt::Display for HotspotError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidPercentile => write!(f, "percentile must be between 0 and 100"),
            Self::NonFiniteSample => write!(f, "signal samples must be finite"),
        }
    }
}

impl std::error::Error for HotspotError {}

/// Simple hotspot detector based on a percentile threshold.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PercentileHotspot {
    /// Percentile cut-off, such as 80.0 for the top 20% of samples.
    pub percentile: f64,
}

impl PercentileHotspot {
    /// Detect hotspots, returning an empty vector for invalid input.
    ///
    /// Prefer [`PercentileHotspot::try_detect`] to distinguish errors.
    pub fn detect(&self, signal: &[f64]) -> Vec<usize> {
        self.try_detect(signal).unwrap_or_default()
    }

    /// Detect indices whose values meet the requested percentile threshold.
    pub fn try_detect(&self, signal: &[f64]) -> Result<Vec<usize>, HotspotError> {
        if !self.percentile.is_finite() || !(0.0..=100.0).contains(&self.percentile) {
            return Err(HotspotError::InvalidPercentile);
        }
        if signal.iter().any(|value| !value.is_finite()) {
            return Err(HotspotError::NonFiniteSample);
        }
        if signal.is_empty() {
            return Ok(Vec::new());
        }

        let mut sorted = signal.to_vec();
        sorted.sort_by(f64::total_cmp);

        let index = if self.percentile == 100.0 {
            sorted.len() - 1
        } else {
            ((self.percentile / 100.0) * sorted.len() as f64).floor() as usize
        };
        let threshold = sorted[index.min(sorted.len() - 1)];

        Ok(signal
            .iter()
            .enumerate()
            .filter_map(|(i, &v)| if v >= threshold { Some(i) } else { None })
            .collect())
    }
}

impl HotspotDetector for PercentileHotspot {
    fn detect(&self, signal: &[f64]) -> Vec<usize> {
        self.detect(signal)
    }
}
