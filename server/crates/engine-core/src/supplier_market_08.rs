//! TAC SCM-08 supplier-market primitives transcribed from CMU-ISR-08-117.
//!
//! The fixed TAC SCM-08 runtime uses these primitives for capacity planning
//! and normalized reputation. The module contains only equations whose
//! structure is sufficiently clear in the published 2008 specification. It
//! does not yet implement tier-wise RFQ price optimization, conflict-set
//! detection/iteration, or the supplier's full daily shipment queue.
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
pub fn willingness_factor_ppm(lead_time: u32, short_horizon: u32, decline_per_day_ppm: u32) -> u32 {
    if lead_time <= short_horizon {
        return 1_000_000;
    }
    1_000_000_u32.saturating_sub(decline_per_day_ppm.saturating_mul(lead_time - short_horizon))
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
    let committed = i64::try_from(committed_milli).map_err(|_| SupplierMarket08Error::Overflow)?;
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

/// A request in one TAC SCM-08 conflict set, after reserve-price filtering
/// and individual-capacity reduction (q'_r).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PartialOfferRequest {
    pub quantity: u32,
    pub reputation_ppm: u32,
    pub due_day: u32,
}

/// Equation (24): distribute a conflict-set excess in proportion to
/// q'_r / reputation_r^3. The returned quantities are the partial offers.
///
/// Integer apportionment uses largest remainders so the total reduction is
/// exactly conflict_excess. Equal remainders currently prefer earlier due
/// dates, then input order; this is a provisional deterministic fallback,
/// not a tie rule stated by the 2008 specification.
pub fn allocate_conflict_set(
    requests: &[PartialOfferRequest],
    conflict_excess: u32,
) -> Result<Vec<u32>, SupplierMarket08Error> {
    const WEIGHT_SCALE: u128 = 1_000_000_000_000_000_000_000_000_000_000;
    let mut total_quantity = 0_u128;
    let mut weights = Vec::with_capacity(requests.len());
    for request in requests {
        if request.reputation_ppm == 0 || request.reputation_ppm > 1_000_000 {
            return Err(SupplierMarket08Error::InvalidReputation);
        }
        total_quantity = total_quantity
            .checked_add(u128::from(request.quantity))
            .ok_or(SupplierMarket08Error::Overflow)?;
        let reputation_cube = u128::from(request.reputation_ppm)
            .checked_pow(3)
            .ok_or(SupplierMarket08Error::Overflow)?;
        let weight = u128::from(request.quantity)
            .checked_mul(WEIGHT_SCALE)
            .ok_or(SupplierMarket08Error::Overflow)?
            / reputation_cube;
        weights.push(weight);
    }

    let reduction_target = u128::from(conflict_excess).min(total_quantity);
    if reduction_target == 0 || total_quantity == 0 {
        return Ok(requests.iter().map(|request| request.quantity).collect());
    }

    let mut reductions = vec![0_u32; requests.len()];
    let mut remaining = reduction_target;
    while remaining > 0 {
        let active = (0..requests.len())
            .filter(|index| reductions[*index] < requests[*index].quantity && weights[*index] > 0)
            .collect::<Vec<_>>();
        if active.is_empty() {
            return Err(SupplierMarket08Error::Overflow);
        }
        let total_weight = active.iter().try_fold(0_u128, |sum, index| {
            sum.checked_add(weights[*index])
                .ok_or(SupplierMarket08Error::Overflow)
        })?;
        let mut assigned = 0_u128;
        let mut remainders = Vec::with_capacity(active.len());
        for index in active {
            let numerator = remaining
                .checked_mul(weights[index])
                .ok_or(SupplierMarket08Error::Overflow)?;
            let share = numerator / total_weight;
            let capacity_left = u128::from(requests[index].quantity - reductions[index]);
            let allocation = share.min(capacity_left);
            reductions[index] = reductions[index]
                .checked_add(
                    u32::try_from(allocation).map_err(|_| SupplierMarket08Error::Overflow)?,
                )
                .ok_or(SupplierMarket08Error::Overflow)?;
            assigned = assigned
                .checked_add(allocation)
                .ok_or(SupplierMarket08Error::Overflow)?;
            if allocation < capacity_left {
                remainders.push((index, numerator % total_weight));
            }
        }
        remaining = remaining
            .checked_sub(assigned)
            .ok_or(SupplierMarket08Error::Overflow)?;
        if remaining == 0 {
            break;
        }
        remainders.sort_by(
            |(left_index, left_remainder), (right_index, right_remainder)| {
                right_remainder
                    .cmp(left_remainder)
                    .then_with(|| {
                        requests[*left_index]
                            .due_day
                            .cmp(&requests[*right_index].due_day)
                    })
                    .then_with(|| left_index.cmp(right_index))
            },
        );
        for (index, _) in remainders {
            if remaining == 0 {
                break;
            }
            if reductions[index] < requests[index].quantity {
                reductions[index] += 1;
                remaining -= 1;
            }
        }
    }

    requests
        .iter()
        .zip(reductions)
        .map(|(request, reduction)| {
            request
                .quantity
                .checked_sub(reduction)
                .ok_or(SupplierMarket08Error::Overflow)
        })
        .collect()
}

/// The caller passes only conflict-set requests and capacity buckets after
/// reserving existing orders and non-conflict partial offers. Bucket zero
/// is the first date on which a shipment can be made.
pub fn earliest_complete_days(
    requests: &[PartialOfferRequest],
    daily_available_capacity: &[u64],
    first_delivery_day: u32,
) -> Result<Vec<Option<u32>>, SupplierMarket08Error> {
    let mut remaining = requests
        .iter()
        .map(|request| u64::from(request.quantity))
        .collect::<Vec<_>>();
    let mut completed = vec![None; requests.len()];
    for request in requests {
        if request.reputation_ppm == 0 || request.reputation_ppm > 1_000_000 {
            return Err(SupplierMarket08Error::InvalidReputation);
        }
    }

    let mut order = (0..requests.len()).collect::<Vec<_>>();
    order.sort_by(|left, right| {
        requests[*right]
            .reputation_ppm
            .cmp(&requests[*left].reputation_ppm)
            .then_with(|| left.cmp(right))
    });
    let mut tiers: Vec<(u32, Vec<usize>)> = Vec::new();
    for index in order {
        let reputation = requests[index].reputation_ppm;
        if let Some((last_reputation, indices)) = tiers.last_mut() {
            if *last_reputation == reputation {
                indices.push(index);
                continue;
            }
        }
        tiers.push((reputation, vec![index]));
    }

    for (day_index, daily_capacity) in daily_available_capacity.iter().enumerate() {
        let day_offset =
            u32::try_from(day_index).map_err(|_| SupplierMarket08Error::Overflow)?;
        let delivery_day = first_delivery_day
            .checked_add(day_offset)
            .ok_or(SupplierMarket08Error::Overflow)?;
        let mut available = *daily_capacity;

        for (_, tier) in &tiers {
            let mut active = tier
                .iter()
                .copied()
                .filter(|index| remaining[*index] > 0)
                .collect::<Vec<_>>();
            while available > 0 && !active.is_empty() {
                let share = available / active.len() as u64;
                if share == 0 {
                    // Integer remainder: preserve the caller's stable order.
                    // This is a deterministic fallback, not a specified 08 rule.
                    let count = usize::try_from(available)
                        .map_err(|_| SupplierMarket08Error::Overflow)?;
                    for index in active.iter().take(count) {
                        remaining[*index] -= 1;
                        available -= 1;
                        if remaining[*index] == 0 {
                            completed[*index] =
                                Some(requests[*index].due_day.max(delivery_day));
                        }
                    }
                } else {
                    let mut used = 0_u64;
                    for index in &active {
                        let amount = share.min(remaining[*index]);
                        remaining[*index] -= amount;
                        used = used
                            .checked_add(amount)
                            .ok_or(SupplierMarket08Error::Overflow)?;
                        if remaining[*index] == 0 {
                            completed[*index] =
                                Some(requests[*index].due_day.max(delivery_day));
                        }
                    }
                    available = available
                        .checked_sub(used)
                        .ok_or(SupplierMarket08Error::Overflow)?;
                }
                active.retain(|index| remaining[*index] > 0);
            }
            if available == 0 {
                break;
            }
        }
    }

    Ok(completed)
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
        PartialOfferRequest, allocate_conflict_set, available_capacity, earliest_complete_days,
        expected_capacity, free_capacity, reputation_ppm, willing_capacity, willingness_factor_ppm,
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
    fn conflict_set_allocation_matches_the_2008_worked_example() {
        let requests = [
            PartialOfferRequest {
                quantity: 120,
                reputation_ppm: 900_000,
                due_day: 17,
            },
            PartialOfferRequest {
                quantity: 1_500,
                reputation_ppm: 700_000,
                due_day: 17,
            },
            PartialOfferRequest {
                quantity: 2_000,
                reputation_ppm: 900_000,
                due_day: 18,
            },
            PartialOfferRequest {
                quantity: 1_000,
                reputation_ppm: 1_000_000,
                due_day: 19,
            },
        ];
        assert_eq!(
            allocate_conflict_set(&requests, 1_026).unwrap(),
            vec![100, 958, 1_660, 876]
        );
    }

    #[test]
    fn earliest_complete_days_prioritize_reputation_and_share_tied_capacity() {
        // Synthetic capacity buckets exercise the 2008 ordering: the 1.0
        // tier completes first; the 0.9 tier shares the next bucket; the 0.7
        // tier receives capacity only after the 0.9 tier is complete.
        let requests = [
            PartialOfferRequest {
                quantity: 1_000,
                reputation_ppm: 1_000_000,
                due_day: 19,
            },
            PartialOfferRequest {
                quantity: 2_000,
                reputation_ppm: 900_000,
                due_day: 18,
            },
            PartialOfferRequest {
                quantity: 120,
                reputation_ppm: 900_000,
                due_day: 17,
            },
            PartialOfferRequest {
                quantity: 1_500,
                reputation_ppm: 700_000,
                due_day: 17,
            },
        ];
        assert_eq!(
            earliest_complete_days(&requests, &[0, 0, 1_000, 3_620], 18).unwrap(),
            vec![Some(20), Some(21), Some(21), Some(21)]
        );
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
