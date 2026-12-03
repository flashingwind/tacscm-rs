//! TAC SCM-08 supplier-market primitives transcribed from CMU-ISR-08-117.
//!
//! This module is deliberately isolated from the 2026 challenge state machine.
//! It contains only equations whose structure is sufficiently clear in the
//! published 2008 specification. It does not yet implement tier-wise RFQ
//! price optimization, conflict-set allocation, or the supplier's full daily
//! shipment queue.
use crate::arithmetic::{ArithmeticError, round_half_even};

/// Capacity values use milli-units to retain fractional expected capacity
/// without introducing floating-point platform differences.
pub const CAPACITY_SCALE: u128 = 1_000;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SupplierMarket08Error {
    Arithmetic(ArithmeticError),
    InvalidHorizon,
    InvalidReputation,
    Overflow,
}

impl From<ArithmeticError> for SupplierMarket08Error {
    fn from(value: ArithmeticError) -> Self {
        Self::Arithmetic(value)
    }
}

/// Equation (4): expected capacity for lead-time indices 0..=horizon.
pub fn expected_capacity(
    actual_capacity: u32,
    nominal_capacity: u32,
    horizon: usize,
) -> Result<Vec<u64>, SupplierMarket08Error> {
    let nominal = u128::from(nominal_capacity)
        .checked_mul(CAPACITY_SCALE)
        .ok_or(SupplierMarket08Error::Overflow)?;
    let mut values = Vec::with_capacity(horizon.saturating_add(1));
    let mut current = u128::from(actual_capacity)
        .checked_mul(CAPACITY_SCALE)
        .ok_or(SupplierMarket08Error::Overflow)?;
    values.push(u64::try_from(current).map_err(|_| SupplierMarket08Error::Overflow)?);
    for _ in 0..horizon {
        current = round_half_even(
            current
                .checked_mul(99)
                .and_then(|v| v.checked_add(nominal))
                .ok_or(SupplierMarket08Error::Overflow)?,
            100,
        )?;
        values.push(u64::try_from(current).map_err(|_| SupplierMarket08Error::Overflow)?);
    }
    Ok(values)
}

/// Equation (5): willingness factor, in parts per million.
pub fn willingness_factor_ppm(
    lead_time: u32,
    short_horizon: u32,
    decline_per_day_ppm: u32,
) -> u32 {
    if lead_time <= short_horizon {
        return 1_000_000;
    }
    1_000_000_u32.saturating_sub(
        decline_per_day_ppm.saturating_mul(lead_time - short_horizon),
    )
}

/// Applies equation (5) to milli-capacity, rounded to the nearest milli-unit.
pub fn willing_capacity(
    expected_capacity_milli: u64,
    lead_time: u32,
    short_horizon: u32,
    decline_per_day_ppm: u32,
) -> Result<u64, SupplierMarket08Error> {
    let factor = willingness_factor_ppm(lead_time, short_horizon, decline_per_day_ppm);
    let value = round_half_even(
        u128::from(expected_capacity_milli)
            .checked_mul(u128::from(factor))
            .ok_or(SupplierMarket08Error::Overflow)?,
        1_000_000,
    )?;
    u64::try_from(value).map_err(|_| SupplierMarket08Error::Overflow)
}

/// Equation (6): free capacity after existing commitments.
pub fn free_capacity(
    willing_milli: u64,
    committed_milli: u64,
) -> Result<i64, SupplierMarket08Error> {
    let willing = i64::try_from(willing_milli).map_err(|_| SupplierMarket08Error::Overflow)?;
    let committed =
        i64::try_from(committed_milli).map_err(|_| SupplierMarket08Error::Overflow)?;
    willing
        .checked_sub(committed)
        .ok_or(SupplierMarket08Error::Overflow)
}

/// Equation (7), expressed for a zero-based lead-time index.
///
/// free_capacity[0] is the capacity bucket for the first future production
/// day (d+1). inventory_milli is inventory after the current day's shipments.
/// The suffix minimum reserves capacity needed to satisfy later commitments.
pub fn available_capacity(
    inventory_milli: i64,
    free_capacity: &[i64],
    lead_time: usize,
) -> Result<i64, SupplierMarket08Error> {
    if lead_time > free_capacity.len() {
        return Err(SupplierMarket08Error::InvalidHorizon);
    }
    let mut through_due = i128::from(inventory_milli);
    for value in free_capacity.iter().take(lead_time) {
        through_due = through_due
            .checked_add(i128::from(*value))
            .ok_or(SupplierMarket08Error::Overflow)?;
    }

    let mut suffix = 0_i128;
    let mut minimum_suffix = 0_i128;
    for value in free_capacity.iter().skip(lead_time) {
        suffix = suffix
            .checked_add(i128::from(*value))
            .ok_or(SupplierMarket08Error::Overflow)?;
        minimum_suffix = minimum_suffix.min(suffix);
    }
    let available = through_due
        .checked_add(minimum_suffix)
        .ok_or(SupplierMarket08Error::Overflow)?;
    i64::try_from(available).map_err(|_| SupplierMarket08Error::Overflow)
}

/// Equations (8)-(9): normalized supplier reputation, in parts per million.
/// purchased and offered are cumulative quantities, excluding the common
/// initial endowment and daily recovery; those are added by the caller.
pub fn reputation_ppm(
    purchased: u64,
    offered: u64,
    initial_endowment: u64,
    daily_recovery: u64,
    day: u32,
    acceptable_ratio_ppm: u32,
) -> Result<u32, SupplierMarket08Error> {
    if acceptable_ratio_ppm == 0 || acceptable_ratio_ppm > 1_000_000 {
        return Err(SupplierMarket08Error::InvalidReputation);
    }
    let recovery = u128::from(daily_recovery)
        .checked_mul(u128::from(day))
        .ok_or(SupplierMarket08Error::Overflow)?;
    let purchased_total = u128::from(initial_endowment)
        .checked_add(u128::from(purchased))
        .and_then(|v| v.checked_add(recovery))
        .ok_or(SupplierMarket08Error::Overflow)?;
    let offered_total = u128::from(initial_endowment)
        .checked_add(u128::from(offered))
        .and_then(|v| v.checked_add(recovery))
        .ok_or(SupplierMarket08Error::Overflow)?;
    let normalized = if offered_total == 0 {
        1_000_000
    } else {
        let numerator = purchased_total
            .checked_mul(1_000_000_000_000)
            .ok_or(SupplierMarket08Error::Overflow)?;
        let denominator = offered_total
            .checked_mul(u128::from(acceptable_ratio_ppm))
            .ok_or(SupplierMarket08Error::Overflow)?;
        (numerator / denominator).min(1_000_000)
    };
    u32::try_from(normalized).map_err(|_| SupplierMarket08Error::Overflow)
}

#[cfg(test)]
mod tests {
    use super::{
        available_capacity, expected_capacity, free_capacity, reputation_ppm,
        willingness_factor_ppm, willing_capacity,
    };

    #[test]
    fn expected_capacity_matches_99_1_recurrence() {
        assert_eq!(
            expected_capacity(550, 550, 2).unwrap(),
            vec![550_000, 550_000, 550_000]
        );
        assert_eq!(
            expected_capacity(450, 550, 2).unwrap(),
            vec![450_000, 451_000, 451_990]
        );
    }

    #[test]
    fn standard_willing_capacity_horizon_is_twenty_days() {
        assert_eq!(willingness_factor_ppm(20, 20, 5_000), 1_000_000);
        assert_eq!(willingness_factor_ppm(21, 20, 5_000), 995_000);
        assert_eq!(willingness_factor_ppm(40, 20, 5_000), 900_000);
        assert_eq!(willing_capacity(550_000, 40, 20, 5_000).unwrap(), 495_000);
    }

    #[test]
    fn available_capacity_reserves_later_commitments() {
        let free = [100_000, -80_000, 30_000];
        assert_eq!(free_capacity(120_000, 20_000).unwrap(), 100_000);
        assert_eq!(available_capacity(0, &free, 0).unwrap(), 0);
        assert_eq!(available_capacity(0, &free, 1).unwrap(), 20_000);
        assert_eq!(available_capacity(0, &free, 2).unwrap(), 20_000);
        assert_eq!(available_capacity(0, &free, 3).unwrap(), 50_000);
    }

    #[test]
    fn reputation_uses_initial_endowment_and_daily_recovery() {
        assert_eq!(
            reputation_ppm(0, 0, 2_000, 100, 0, 450_000).unwrap(),
            1_000_000
        );
        assert_eq!(
            reputation_ppm(0, 6_000, 2_000, 100, 0, 450_000).unwrap(),
            555_555
        );
        assert_eq!(
            reputation_ppm(0, 6_000, 2_000, 100, 10, 450_000).unwrap(),
            740_740
        );
    }
}
