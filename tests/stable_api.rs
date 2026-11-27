use curvature::{
    CurvatureSignal, HaarWavelet, HotspotError, PathError, PathEvaluator, PercentileHotspot,
    ReconstructionError, Signal, TrajectoryPath, TransformError, WaveletBasis, WaveletEngine,
    WaveletTransform, WaveletTransformStruct, compute_entropy,
};

fn assert_close(actual: &[f64], expected: &[f64]) {
    assert_eq!(actual.len(), expected.len());
    for (actual, expected) in actual.iter().zip(expected) {
        assert!((actual - expected).abs() < 1e-12, "{actual} != {expected}");
    }
}

#[test]
fn reconstruction_validates_input_and_includes_endpoint() {
    let signal = CurvatureSignal {
        positions: vec![0.0, 2.0],
        values: vec![1.0, 3.0],
    };
    assert_eq!(
        signal.try_reconstruct(4).unwrap(),
        [1.0, 1.5, 2.0, 2.5, 3.0]
    );

    let mismatched = CurvatureSignal {
        positions: vec![0.0],
        values: Vec::new(),
    };
    assert!(matches!(
        mismatched.try_reconstruct(4),
        Err(ReconstructionError::LengthMismatch { .. })
    ));
}

#[test]
fn reconstruction_rejects_invalid_input() {
    let invalid_position = CurvatureSignal {
        positions: vec![1.0, 1.0],
        values: vec![0.0, 1.0],
    };
    assert_eq!(
        invalid_position.try_reconstruct(2),
        Err(ReconstructionError::InvalidPosition)
    );

    let invalid_value = CurvatureSignal {
        positions: vec![0.0, 1.0],
        values: vec![0.0, f64::NAN],
    };
    assert_eq!(
        invalid_value.try_reconstruct(2),
        Err(ReconstructionError::InvalidValue)
    );

    let valid = CurvatureSignal {
        positions: vec![0.0, 1.0],
        values: vec![0.0, 1.0],
    };
    assert_eq!(
        valid.try_reconstruct(0),
        Err(ReconstructionError::InvalidResolution)
    );
}

#[test]
fn frequency_estimation_reports_uniform_bins_and_rejects_irregular_input() {
    let uniform = CurvatureSignal {
        positions: vec![0.0, 0.25, 0.5, 0.75],
        values: vec![0.0, 1.0, 0.0, -1.0],
    };
    let spectrum = uniform.try_estimate_frequencies(1).unwrap();
    assert!((spectrum[0].0 - 1.0).abs() < 1e-12);
    assert!(spectrum.iter().all(|(frequency, power)| {
        frequency.is_finite() && *frequency > 0.0 && power.is_finite()
    }));

    let irregular = CurvatureSignal {
        positions: vec![0.0, 0.2, 0.5],
        values: vec![1.0, 2.0, 1.0],
    };
    assert_eq!(
        irregular.try_estimate_frequencies(2),
        Err(ReconstructionError::NonUniformSampling)
    );
}

#[test]
fn haar_wavelet_round_trips_even_signals() {
    let signal = Signal::new(vec![1.0, 3.0, -2.0, 4.0]);
    let coefficients = HaarWavelet::decompose(&signal).unwrap();
    let restored = HaarWavelet::reconstruct(&coefficients).unwrap();
    assert_close(restored.as_slice(), signal.as_slice());
}

#[test]
fn multilevel_smoothing_preserves_length_and_zero_threshold_round_trips() {
    let input = (0..17).map(|value| value as f64).collect::<Vec<_>>();
    let smoother = WaveletTransformStruct {
        levels: 3,
        threshold: 0.0,
    };
    let output = smoother.try_smooth(&input).unwrap();

    assert_eq!(output.len(), input.len());
    assert_close(&output, &input);
    assert!(smoother.try_smooth(&[]).unwrap().is_empty());
}

#[test]
fn smoothing_rejects_invalid_input() {
    let smoother = WaveletTransformStruct {
        levels: 1,
        threshold: f64::INFINITY,
    };
    assert!(smoother.try_smooth(&[1.0]).is_err());

    let finite = WaveletTransformStruct {
        levels: 1,
        threshold: 0.0,
    };
    assert!(finite.try_smooth(&[f64::NAN]).is_err());
    assert_close(
        &finite.try_smooth(&[1.0, 1.0, 3.0, 3.0]).unwrap(),
        &[1.0, 1.0, 3.0, 3.0],
    );
}

#[test]
fn hotspot_detection_validates_and_handles_boundaries() {
    let detector = PercentileHotspot { percentile: 80.0 };
    assert_eq!(detector.try_detect(&[1.0, 4.0, 2.0, 5.0, 3.0]), Ok(vec![3]));
    assert_eq!(
        PercentileHotspot { percentile: 101.0 }.try_detect(&[1.0]),
        Err(HotspotError::InvalidPercentile)
    );
    assert_eq!(
        detector.try_detect(&[f64::INFINITY]),
        Err(HotspotError::NonFiniteSample)
    );
}

#[test]
fn trajectory_metrics_are_geometric_distances() {
    let evaluator = TrajectoryPath { dz_dt: 0.0 };
    let metrics = evaluator.try_evaluate(&[0.0, 0.0, 0.0], 0.5).unwrap();
    assert!((metrics.length - 1.5).abs() < 1e-12);
    assert!((metrics.manhattan_distance - 1.5).abs() < 1e-12);
    assert_eq!(metrics.x, [0.5, 1.0, 1.5]);

    assert_eq!(
        evaluator.try_evaluate(&[0.0], 0.0),
        Err(PathError::InvalidTimeStep)
    );
    assert_eq!(
        evaluator.try_evaluate(&[f64::NAN], 0.1),
        Err(PathError::NonFiniteCurvature)
    );
    assert_eq!(
        PathEvaluator::evaluate(&evaluator, &[0.0], 0.25).length,
        0.25
    );
}

#[test]
fn entropy_is_deterministic_and_energy_independent() {
    assert_eq!(compute_entropy(&[]), 0.0);
    assert_eq!(compute_entropy(&[0.0, 0.0]), 0.0);
    assert!((compute_entropy(&[2.0, 2.0]) - 1.0).abs() < 1e-12);
}

#[test]
fn unknown_custom_transforms_are_explicit_errors() {
    let engine = WaveletEngine::new(
        vec![WaveletBasis::Custom("not-registered".into())],
        curvature::EntropyWeightedFusion,
    );
    assert!(matches!(
        engine.try_decompose_all(&[1.0, 2.0], 1),
        Err(TransformError::UnknownCustomTransform(name)) if name == "not-registered"
    ));
}
