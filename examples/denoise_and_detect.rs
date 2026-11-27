use curvature::{CurvatureSignal, PercentileHotspot, TrajectoryPath, WaveletTransformStruct};

fn main() -> Result<(), Box<dyn std::error::Error>> {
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
    let trajectory = TrajectoryPath { dz_dt: 0.0 }.try_evaluate(&smoothed, 0.01)?;

    println!("samples: {}", smoothed.len());
    println!("hotspots: {hotspots:?}");
    println!("path length: {:.3}", trajectory.length);
    Ok(())
}
