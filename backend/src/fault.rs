use crate::model::webhook::FaultConfig;

/// Rolls the dice for a single incoming request.
pub fn should_apply(config: &FaultConfig) -> bool {
    if !config.enabled || config.probability == 0 {
        return false;
    }

    // Also guards random_ratio, which panics when the numerator exceeds the
    // denominator.
    if config.probability >= 100 {
        return true;
    }

    rand::random_ratio(config.probability as u32, 100)
}
