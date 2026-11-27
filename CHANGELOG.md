# Changelog

## 0.2.0

- Fixed multilevel Haar smoothing so output length and samples are preserved.
- Added validated `try_*` APIs and typed errors for reconstruction, smoothing,
  hotspot detection, and trajectory evaluation.
- Implemented exploratory DFT frequency estimation and removed the public
  frequency no-op.
- Corrected trajectory length and Manhattan displacement calculations.
- Renamed moving-average filters accurately while retaining deprecated aliases.
- Made `Signal`, coupling, node, edge, and graph data constructible or readable.
- Made the semantic/resonance integration opt-in via
  `experimental-semantic`.
- Removed `ndarray` and `omni-wave` from the default dependency graph.
- Added packaged examples and expanded correctness tests.
