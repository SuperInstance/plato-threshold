use plato_threshold::{AdaptiveThreshold, StaticThreshold, ThresholdConfig, ThresholdMethod};
#[test]
fn warmup_passes_everything() {
    let mut t = AdaptiveThreshold::new(ThresholdConfig::default());
    t.update(1.0);
    let r = t.check(1e9);
    assert!(r.within_range && r.confidence == 0.0);
}
#[test]
fn nan_and_inverted_range() {
    let s = StaticThreshold::new(10.0, 0.0);
    assert!(!s.check(5.0).within_range);
    let r = s.check(f64::NAN);
    assert!(!r.within_range && r.distance_from_range.is_nan() && r.confidence == 0.0);
}
#[test]
fn check_does_not_learn() {
    let mut t = AdaptiveThreshold::new(ThresholdConfig {
        method: ThresholdMethod::Percentile {
            lower: 0.0,
            upper: 100.0,
        },
        warmup_samples: 2,
        sensitivity: 2.0,
    });
    t.update(0.0);
    t.update(10.0);
    assert!(!t.check(100.0).within_range);
    assert!(!t.check(100.0).within_range); // unchanged by checking
    assert_eq!(t.history.len(), 2);
}
