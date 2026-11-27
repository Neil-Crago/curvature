/// Coherence module: manages coherence pulses to maintain signal integrity
/// and reduce entropy in belief tensors.
/// This module defines traits and implementations for triggering coherence
/// pulses based on entropy thresholds.
use crate::resonance::EntangleMap;
use coheron::CoheronError;
use coheron::traits::BeliefTensor;

/// A coherence pulse triggers when a belief exceeds an entropy threshold.
pub trait CoherencePulse<B, E>
where
    B: BeliefTensor,
    E: EntangleMap,
{
    /// Trigger a coherence intervention for the given belief and entanglement map.
    fn trigger(&mut self, belief: &mut B, entanglement: &mut E) -> Result<(), CoheronError>;
    /// Determine whether the coherence pulse should fire for the provided belief.
    fn should_trigger(&self, belief: &B) -> Result<bool, CoheronError>;
}

/// A simple entropy-driven coherence pulse implementation.
pub struct EntropyPulse {
    /// Entropy threshold that triggers the pulse.
    pub threshold: f64,
}

impl<B, E> CoherencePulse<B, E> for EntropyPulse
where
    B: BeliefTensor,
    E: EntangleMap,
{
    fn should_trigger(&self, belief: &B) -> Result<bool, CoheronError> {
        Ok(belief.entropy()? > self.threshold)
    }

    fn trigger(&mut self, _belief: &mut B, _entanglement: &mut E) -> Result<(), CoheronError> {
        // This experimental pulse is intentionally an observation point only.
        Ok(())
    }
}
