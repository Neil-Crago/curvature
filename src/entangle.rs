/// Entangle map implementation for semantic domains.
use crate::resonance::EntangleMap;
use std::collections::HashMap;

/// Identifies a semantic domain used by the entanglement model.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum SemanticDomain {
    /// Biological or living-system domain.
    Biological,
    /// Quantum or probabilistic domain.
    Quantum,
    /// Linguistic or symbolic domain.
    Linguistic,
    /// Cognitive or reasoning domain.
    Cognitive,
}

/// Describes the interaction between two semantic domains.
#[derive(Debug, Clone, PartialEq)]
pub struct Coupling {
    /// Effective interaction strength.
    pub strength: f64,
    /// Phase offset between domains.
    pub phase_shift: f64,
}

impl Coupling {
    /// Construct a coupling strength and phase offset.
    pub fn new(strength: f64, phase_shift: f64) -> Self {
        Self {
            strength,
            phase_shift,
        }
    }
}

/// A simple in-memory map of domain-to-domain coupling values.
#[derive(Debug, Default)]
pub struct SimpleEntangleMap {
    map: HashMap<(SemanticDomain, SemanticDomain), Coupling>,
}

impl EntangleMap for SimpleEntangleMap {
    type Domain = SemanticDomain;
    type Coupling = Coupling;

    fn new() -> Self {
        SimpleEntangleMap {
            map: HashMap::new(),
        }
    }

    fn get_coupling(&self, a: &SemanticDomain, b: &SemanticDomain) -> Coupling {
        self.map
            .get(&(a.clone(), b.clone()))
            .cloned()
            .unwrap_or(Coupling::new(0.0, 0.0))
    }

    fn update_coupling(&mut self, a: &SemanticDomain, b: &SemanticDomain, delta: Coupling) {
        self.map.insert((a.clone(), b.clone()), delta);
    }
}

impl SimpleEntangleMap {
    /// Create an empty coupling map.
    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            map: HashMap::with_capacity(capacity),
        }
    }
}
