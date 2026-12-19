//! Kani proof harnesses for the control plans.

use super::AeTargets;

/// Checks that the exposure targets exist exactly for the levels -5 to 5, never overflow,
/// and keep their order: fast low, stable low, stable high, fast high.
#[kani::proof]
fn ae_targets_are_ordered() {
    let level: i8 = kani::any();
    let targets = AeTargets::for_level(level);

    assert_eq!(
        targets.is_some(),
        (-5..=5).contains(&level),
        "the range is -5 to 5"
    );
    if let Some(t) = targets {
        assert!(
            t.fast_low <= t.stable_low,
            "fast low is below the stable range"
        );
        assert!(
            t.stable_low <= t.stable_high,
            "the stable range is not empty"
        );
        assert!(
            t.stable_high <= t.fast_high,
            "fast high is above the stable range"
        );
    }
}
