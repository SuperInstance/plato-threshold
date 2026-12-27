# plato-threshold

Static and adaptive threshold ranges over a stream of `f64` samples:
a fixed `[min, max]` check, or a range learned from history by moving
average, exponential smoothing, percentile, or mean ± k·σ. Checking a
value never updates history; feeding samples is a separate, explicit
step.

```toml
[dependencies]
plato-threshold = "0.1.1"
```

## Why it exists

Is this reading inside the normal band, and how far outside is it when
it is not? `StaticThreshold` answers against a fixed band;
`AdaptiveThreshold` learns the band from samples the caller feeds it.
It is not anomaly detection with a false-positive guarantee, not a
deadband filter with hysteresis, and it does not decide what to do
about an out-of-range value. Licence is now MIT (manifest, README, and
LICENSE aligned); the unused `uuid` dependency was removed.

## Theory

`ThresholdRange { min, max }` contains `v` iff `min <= v <= max`
(inclusive; `min > max` contains nothing). A check returns
`within_range`, `distance_from_range` (0 inside, else distance to the
nearest bound), and `confidence`. NaN input is special-cased:
not within, distance NaN, confidence 0.

Adaptive: history accumulates via `update(v)` (NaN ignored, everything
else kept forever — unbounded). Until `history.len() >=
warmup_samples`, the range is `(-∞, +∞)`: everything is within range
and confidence is 0. After warmup, by method:

- `Static`: centre = mean of all history, spread = population σ
  (divided by n, not n−1). Despite the name this is not a fixed band.
- `MovingAverage { window }`: centre = last value of the trailing
  moving average (partial windows at the start; `window = 0` means no
  smoothing), spread = population σ of all history *around that
  centre*, which inflates σ when the series drifts.
- `ExponentialSmoothing { alpha }`: centre = last smoothed value,
  `s_t = α·x_t + (1−α)·s_{t−1}`, `s_0 = x_0`, α clamped to `[0, 1]`;
  spread as above.
- `Percentile { lower, upper }`: range is exactly
  `[percentile(lower), percentile(upper)]` with linear interpolation
  on the sorted history; `sensitivity` is ignored.

For the first three, range = centre ± sensitivity·spread.
Confidence after warmup is `min(1, n / (3 · warmup_samples))` — a
sample-count heuristic, not a probability. Free functions
`moving_average`, `exponential_smoothing`, `percentile` expose the
pieces; `percentile` of empty/all-NaN data is NaN, p clamped to
`[0, 100]`. Costs: `current_range` recomputes from full history every
call — O(n·window) for moving average, O(n log n) for percentile.

## Worked example

History 1..=10, percentile method at 10/90: sorted data, index
`0.1·9 = 0.9` → 1.9; index `0.9·9 = 8.1` → 9.1. Range `[1.9, 9.1]`, so
10 is outside by 0.9.

```rust
use plato_threshold::{percentile, AdaptiveThreshold, ThresholdConfig, ThresholdMethod};

assert!((percentile(&[1.0, 2.0, 3.0, 4.0], 50.0) - 2.5).abs() < 1e-12);
let mut t = AdaptiveThreshold::new(ThresholdConfig {
    method: ThresholdMethod::Percentile { lower: 10.0, upper: 90.0 },
    warmup_samples: 5,
    sensitivity: 2.0,
});
for v in 1..=10 { t.update(v as f64); }
let r = t.current_range();
assert!((r.min - 1.9).abs() < 1e-12 && (r.max - 9.1).abs() < 1e-12);
let check = t.check(10.0);
assert!(!check.within_range && (check.distance_from_range - 0.9).abs() < 1e-12);
```

## API guide

`StaticThreshold::new(min, max).check(v)`; `AdaptiveThreshold::new(
ThresholdConfig)`, `update(v)`, `is_warmed_up()`, `current_range()`,
`check(v)`; `ThresholdConfig::default()` is moving-average window 10,
warmup 5, sensitivity 2. Types derive serde traits. No `Result`, no
panics on NaN/empty input (sentinels above).

## Honest limitations

- History is unbounded and every range computation rescans it.
- Warmup means "everything passes": do not gate safety on an unwarmed
  threshold.
- Updating with anomalous samples widens the band (the caller chooses
  what to feed; `check` alone never learns).
- Confidence is a heuristic count ratio, not a calibrated probability.
- σ is population σ around a possibly-drifted centre (see Theory).

## Not this? Look next

- Need discrete health states with failure counts? Use
  [flux-keeper](https://github.com/SuperInstance/flux-keeper).
- Need P0/P1/P2 ordering once values are classified? Use
  [plato-tile-priority](https://github.com/SuperInstance/plato-tile-priority).
- Need robust outlier statistics (median/MAD, isolation)? Use a
  statistics crate; mean/σ bands are not robust.

## Goes with

Recipe: sensor/tile metric stream → `check` each value → `update` only
values policy accepts as normal → escalate out-of-range tiles into
[plato-tile-priority](https://github.com/SuperInstance/plato-tile-priority)
as P0. Companions: [flux-keeper](https://github.com/SuperInstance/flux-keeper)
(discrete liveness beside continuous bands). Handoff types: `f64`
samples in, `ThresholdResult` out.

## Help improve / expand

- Cap history with a ring buffer option; invariant: percentile range
  over the retained window matches recomputation.
- Add median/MAD method; done when a test shows it ignoring an outlier
  that moves the mean/σ band.
- A warmed-up range that excludes the bulk of its own training history
  under the percentile method falsifies the theory — submit it.

## References

- Hyndman, R. J. & Fan, Y. (1996). Sample quantiles in statistical
  packages. *Amer. Statist.* 50(4). (The linear-interpolation
  percentile used here is their type 7.)

MIT. Dependency: `serde`.
