/// Path evaluator module: evaluates paths based on curvature signals.
/// Defines structures and methods for computing path metrics.
/// Aggregate path metrics computed from a curvature signal.
#[derive(Debug, Clone, PartialEq)]
pub struct PathMetrics {
    /// Total path length traversed.
    pub length: f64,
    /// Manhattan-style displacement of the trajectory.
    pub manhattan_distance: f64,
    /// X coordinates for the simulated path.
    pub x: Vec<f64>,
    /// Y coordinates for the simulated path.
    pub y: Vec<f64>,
}

/// Errors produced while evaluating a trajectory.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PathError {
    /// The time step must be finite and positive.
    InvalidTimeStep,
    /// A curvature sample is non-finite.
    NonFiniteCurvature,
}

impl std::fmt::Display for PathError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidTimeStep => write!(f, "time step must be finite and positive"),
            Self::NonFiniteCurvature => write!(f, "curvature samples must be finite"),
        }
    }
}

impl std::error::Error for PathError {}

/// Simple trajectory evaluator that projects curvature into a 2D path.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TrajectoryPath {
    /// Reserved z-axis bias retained for compatibility; not applied in 2D evaluation.
    pub dz_dt: f64,
}

impl TrajectoryPath {
    /// Evaluate a trajectory, returning empty metrics for invalid input.
    ///
    /// Prefer [`TrajectoryPath::try_evaluate`] for explicit validation.
    pub fn evaluate(&self, curvature: &[f64], dt: f64) -> PathMetrics {
        self.try_evaluate(curvature, dt).unwrap_or(PathMetrics {
            length: 0.0,
            manhattan_distance: 0.0,
            x: Vec::new(),
            y: Vec::new(),
        })
    }

    /// Evaluate a curvature-driven trajectory over a positive time step.
    pub fn try_evaluate(&self, curvature: &[f64], dt: f64) -> Result<PathMetrics, PathError> {
        if !dt.is_finite() || dt <= 0.0 {
            return Err(PathError::InvalidTimeStep);
        }
        if curvature.iter().any(|value| !value.is_finite()) {
            return Err(PathError::NonFiniteCurvature);
        }

        let mut x = Vec::with_capacity(curvature.len());
        let mut y = Vec::with_capacity(curvature.len());

        let mut angle = 0.0;
        let mut px = 0.0;
        let mut py = 0.0;
        let mut length = 0.0;

        for &k in curvature {
            angle += k * dt;
            let dx = angle.cos() * dt;
            let dy = angle.sin() * dt;
            px += dx;
            py += dy;
            length += dx.hypot(dy);

            x.push(px);
            y.push(py);
        }

        let manhattan =
            x.last().copied().unwrap_or(0.0).abs() + y.last().copied().unwrap_or(0.0).abs();

        Ok(PathMetrics {
            length,
            manhattan_distance: manhattan,
            x,
            y,
        })
    }
}

impl crate::core::PathEvaluator for TrajectoryPath {
    fn evaluate(&self, signal: &[f64], dt: f64) -> PathMetrics {
        self.evaluate(signal, dt)
    }
}
