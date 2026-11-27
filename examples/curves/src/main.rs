use curvature::prelude::*;

fn smooth_signal(signal: &[f64]) -> Result<Vec<f64>, curvature::TransformError> {
    let wavelet = WaveletTransformStruct {
        levels: 2,
        threshold: 0.1,
    };
    wavelet.try_smooth(signal)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Curvature example");
    println!("-----------------");

    let positions = vec![0.0, 0.2, 0.5, 0.7, 1.0];
    let values = vec![1.0, 1.5, 0.8, 2.0, 1.2];
    let signal = CurvatureSignal { positions, values };

    let reconstructed = signal.try_reconstruct(10)?;
    println!("Reconstructed signal: {:?}", reconstructed);

    let detector = PercentileHotspot { percentile: 80.0 };
    let hotspots = detector.try_detect(&reconstructed)?;
    println!("Hotspot indices: {:?}", hotspots);

    let evaluator = TrajectoryPath { dz_dt: 0.1 };
    let metrics = evaluator.try_evaluate(&reconstructed, 0.01)?;
    println!(
        "Path length: {:.2}, Manhattan distance: {:.2}",
        metrics.length, metrics.manhattan_distance
    );

    let smoothed = smooth_signal(&reconstructed)?;
    println!("Smoothed signal: {:?}", smoothed);
    Ok(())
}