//! TAC SCM-08 supplier-market primitives transcribed from CMU-ISR-08-117.
//!
//! The runtime integrates 2008 capacity planning, reputation, price calculation,
//! reserve-price tier optimization, and earliest-complete scheduling. The narrow
//! production allocation fallback is isolated and explicitly labeled as fork-derived;
//! it is not an official 2008 rule. The Equation (24) proportional-reduction helper
//! remains available as a source-reference implementation and is not the production
//! allocator. RFQ quantity stages keep q_r, q'_r, and q_r^partial distinct.
use std::cmp::Ordering;
use std::collections::BinaryHeap;

use crate::arithmetic::{AllocationRequest, ArithmeticError, round_half_even};

/// Capacity values use milli-units to retain fractional expected capacity
/// without introducing floating-point platform differences.
pub const CAPACITY_SCALE: u128 = 1_000;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SupplierMarket08Error {
    Arithmetic(ArithmeticError),
    InvalidHorizon,
    InvalidPriceParameters,
    InvalidReputation,
    InvalidQuantityStages,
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

/// Cumulative willing production available for shipment by due-day offset.
///
/// A due date at offset 2 (the earliest valid RFQ date) can use production
/// from lead-time index 1, i.e. the first production day after the current
/// day. Offset 1 has no production capacity available yet.
pub fn cumulative_willing_supply_by_due_offset(
    inventory: u32,
    expected_capacity_milli: &[u64],
    short_horizon: u32,
    decline_per_day_ppm: u32,
) -> Result<Vec<u64>, SupplierMarket08Error> {
    let mut supply = vec![u64::from(inventory); expected_capacity_milli.len()];
    for due_offset in 2..expected_capacity_milli.len() {
        let lead_time =
            u32::try_from(due_offset - 1).map_err(|_| SupplierMarket08Error::Overflow)?;
        let willing_milli = willing_capacity(
            expected_capacity_milli[due_offset - 1],
            lead_time,
            short_horizon,
            decline_per_day_ppm,
        )?;
        let willing_units = round_half_even(u128::from(willing_milli), CAPACITY_SCALE)?;
        supply[due_offset] = supply[due_offset - 1]
            .checked_add(u64::try_from(willing_units).map_err(|_| SupplierMarket08Error::Overflow)?)
            .ok_or(SupplierMarket08Error::Overflow)?;
    }
    Ok(supply)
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

/// Equations (11)-(14), checked against the original CMU-ISR-08-117 PDF
/// (printed page 10; see the supplier-market formula audit).
///
/// The slices are indexed by production lead time: index 0 is j=1, the first
/// future production day. RFQ quantities are the current day's offers under
/// consideration for the applicable reputation tier; commitments are
/// existing unsatisfied orders. Unlike Equation (7), this calculation uses
/// actual capacity and applies inventory only to existing commitments.
pub fn candidate_price_available_capacity(
    actual_capacity: u32,
    inventory: u64,
    rfq_by_lead: &[u64],
    committed_by_lead: &[u64],
    lead_time: usize,
) -> Result<i64, SupplierMarket08Error> {
    if actual_capacity == 0 || lead_time == 0 {
        return Err(SupplierMarket08Error::InvalidPriceParameters);
    }
    if rfq_by_lead.len() != committed_by_lead.len() || lead_time > rfq_by_lead.len() {
        return Err(SupplierMarket08Error::InvalidHorizon);
    }

    let actual = i128::from(actual_capacity);
    let lead = i128::try_from(lead_time).map_err(|_| SupplierMarket08Error::Overflow)?;
    let rfq_prior = rfq_by_lead[..lead_time]
        .iter()
        .try_fold(0_i128, |sum, value| {
            sum.checked_add(i128::from(*value))
                .ok_or(SupplierMarket08Error::Overflow)
        })?;
    let committed_prior =
        committed_by_lead[..lead_time]
            .iter()
            .try_fold(0_i128, |sum, value| {
                sum.checked_add(i128::from(*value))
                    .ok_or(SupplierMarket08Error::Overflow)
            })?;
    let inventory = i128::from(inventory);
    let prior_inventory_balance = inventory
        .checked_sub(committed_prior)
        .ok_or(SupplierMarket08Error::Overflow)?;
    let prior = lead
        .checked_mul(actual)
        .and_then(|value| value.checked_sub(rfq_prior))
        .and_then(|value| value.checked_add(prior_inventory_balance.min(0)))
        .ok_or(SupplierMarket08Error::Overflow)?;
    let inventory_after_prior = prior_inventory_balance.max(0);

    let mut post = 0_i128;
    let mut rfq_future = 0_i128;
    let mut committed_future = 0_i128;
    for index in lead_time..rfq_by_lead.len() {
        rfq_future = rfq_future
            .checked_add(i128::from(rfq_by_lead[index]))
            .ok_or(SupplierMarket08Error::Overflow)?;
        committed_future = committed_future
            .checked_add(i128::from(committed_by_lead[index]))
            .ok_or(SupplierMarket08Error::Overflow)?;
        let future_days =
            i128::try_from(index + 1 - lead_time).map_err(|_| SupplierMarket08Error::Overflow)?;
        let future_inventory_balance = inventory_after_prior
            .checked_sub(committed_future)
            .ok_or(SupplierMarket08Error::Overflow)?;
        let candidate = future_days
            .checked_mul(actual)
            .and_then(|value| value.checked_sub(rfq_future))
            .and_then(|value| value.checked_add(future_inventory_balance.min(0)))
            .ok_or(SupplierMarket08Error::Overflow)?;
        post = post.min(candidate);
    }

    let available = prior
        .checked_add(post)
        .ok_or(SupplierMarket08Error::Overflow)?;
    i64::try_from(available).map_err(|_| SupplierMarket08Error::Overflow)
}

/// Equation (10): component offer price from pricing availability.
///
/// The availability is the signed result of candidate_price_available_capacity and
/// discount_ppb is the discount factor in parts per billion.
pub fn offer_price(
    base_microcredits: i64,
    discount_ppb: u32,
    available_capacity: i64,
    lead_time: u32,
    actual_capacity: u32,
) -> Result<i64, SupplierMarket08Error> {
    if base_microcredits < 0
        || discount_ppb > 1_000_000_000
        || lead_time == 0
        || actual_capacity == 0
    {
        return Err(SupplierMarket08Error::InvalidPriceParameters);
    }
    let denominator = u128::from(lead_time)
        .checked_mul(u128::from(actual_capacity))
        .ok_or(SupplierMarket08Error::Overflow)?;
    let denominator_signed =
        i128::try_from(denominator).map_err(|_| SupplierMarket08Error::Overflow)?;
    let numerator = denominator_signed
        .checked_mul(1_000_000_000)
        .and_then(|value| {
            value.checked_sub(i128::from(discount_ppb) * i128::from(available_capacity))
        })
        .ok_or(SupplierMarket08Error::Overflow)?;
    if numerator < 0 {
        return Err(SupplierMarket08Error::InvalidPriceParameters);
    }
    let factor_ppb = round_half_even(
        u128::try_from(numerator).map_err(|_| SupplierMarket08Error::Overflow)?,
        denominator,
    )?;
    let price = round_half_even(
        u128::try_from(base_microcredits)
            .map_err(|_| SupplierMarket08Error::Overflow)?
            .checked_mul(factor_ppb)
            .ok_or(SupplierMarket08Error::Overflow)?,
        1_000_000_000,
    )?;
    i64::try_from(price).map_err(|_| SupplierMarket08Error::Overflow)
}

/// One RFQ participating in the Section 4.7.1 reserve-price optimization.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ReservePriceRequest {
    pub quantity: u32,
    pub reputation_ppm: u32,
    /// Production lead time i in Equation (10), not the due-day offset.
    pub lead_time: usize,
    /// None or zero means the TAC SCM-08 unconstrained-reserve convention.
    pub max_unit_price: Option<i64>,
}

/// Section 4.7.1: maximize reserve-price-adjusted quantities tier by tier.
///
/// Equation (10) availability is a minimum of a prior prefix constraint and
/// later cumulative-prefix constraints (Equations 11-14). For a fixed
/// reputation tier, each price constraint therefore yields an upper bound
/// on cumulative RFQ quantity through each future lead time. The optimizer
/// intersects those prefix bounds and fills earlier due dates first, as
/// required by the specification's tie rule.
///
/// RFQs sharing both a reputation tier and due date have identical prices.
/// The source does not specify how an indivisible integer remainder is split
/// among those RFQs; this implementation preserves input order as a local,
/// deterministic fallback.
pub fn optimize_reserve_price_quantities(
    requests: &[ReservePriceRequest],
    actual_capacity: u32,
    inventory: u64,
    committed_by_lead: &[u64],
    base_microcredits: i64,
    discount_ppb: u32,
) -> Result<Vec<u32>, SupplierMarket08Error> {
    if actual_capacity == 0 || base_microcredits < 0 || discount_ppb > 1_000_000_000 {
        return Err(SupplierMarket08Error::InvalidPriceParameters);
    }
    let horizon = committed_by_lead.len();
    for request in requests {
        if request.reputation_ppm == 0 || request.reputation_ppm > 1_000_000 {
            return Err(SupplierMarket08Error::InvalidReputation);
        }
        if request.lead_time == 0 || request.lead_time > horizon {
            return Err(SupplierMarket08Error::InvalidHorizon);
        }
        if request.max_unit_price.is_some_and(|price| price < 0) {
            return Err(SupplierMarket08Error::InvalidPriceParameters);
        }
    }

    let mut tiers = requests
        .iter()
        .map(|request| request.reputation_ppm)
        .collect::<Vec<_>>();
    tiers.sort_unstable_by(|left, right| right.cmp(left));
    tiers.dedup();

    let mut committed_prefix = vec![0_u128; horizon + 1];
    for index in 0..horizon {
        committed_prefix[index + 1] = committed_prefix[index]
            .checked_add(u128::from(committed_by_lead[index]))
            .ok_or(SupplierMarket08Error::Overflow)?;
    }

    let mut tiers = requests
        .iter()
        .map(|request| request.reputation_ppm)
        .collect::<Vec<_>>();
    tiers.sort_unstable_by(|left, right| right.cmp(left));
    tiers.dedup();

    let mut adjusted = vec![0_u32; requests.len()];

    for tier in tiers {
        // A higher tier's reserve constraints must not be affected by, or
        // constrain, lower-reputation RFQs. Rebuild caps for each tier.
        let mut raw_caps = vec![u64::MAX; horizon];
        let tier_indices = requests
            .iter()
            .enumerate()
            .filter_map(|(index, request)| (request.reputation_ppm == tier).then_some(index))
            .collect::<Vec<_>>();
        let mut minimum_reserve_by_lead = vec![None; horizon];
        for index in &tier_indices {
            if let Some(reserve) = requests[*index].max_unit_price.filter(|price| *price > 0) {
                let slot = &mut minimum_reserve_by_lead[requests[*index].lead_time - 1];
                *slot = Some(slot.map_or(reserve, |current: i64| current.min(reserve)));
            }
        }

        // Prefix totals are independent of the RFQ whose price is being
        // constrained. Compute them once per tier rather than rescanning
        // every request inside every future-lead-time binary search.
        let mut current_requested_prefix = vec![0_u64; horizon];
        let mut higher_prefix = vec![0_u64; horizon];
        let mut current_requested_running = 0_u64;
        let mut higher_running = 0_u64;
        for lead_index in 0..horizon {
            for index in &tier_indices {
                if requests[*index].lead_time == lead_index + 1 {
                    current_requested_running = current_requested_running
                        .checked_add(u64::from(requests[*index].quantity))
                        .ok_or(SupplierMarket08Error::Overflow)?;
                }
            }
            for (index, request) in requests.iter().enumerate() {
                if request.reputation_ppm > tier && request.lead_time == lead_index + 1 {
                    higher_running = higher_running
                        .checked_add(u64::from(adjusted[index]))
                        .ok_or(SupplierMarket08Error::Overflow)?;
                }
            }
            current_requested_prefix[lead_index] = current_requested_running;
            higher_prefix[lead_index] = higher_running;
        }
        let max_prefix_requests = current_requested_prefix
            .iter()
            .zip(&higher_prefix)
            .map(|(current, higher)| {
                current
                    .checked_add(*higher)
                    .ok_or(SupplierMarket08Error::Overflow)
            })
            .collect::<Result<Vec<_>, _>>()?;

        for (lead_index, reserve) in minimum_reserve_by_lead.iter().enumerate() {
            let Some(reserve) = reserve else {
                continue;
            };
            let lead_time = lead_index + 1;
            let committed_prior = committed_prefix[lead_time];
            let committed_prior_i128 =
                i128::try_from(committed_prior).map_err(|_| SupplierMarket08Error::Overflow)?;
            let inventory_after_prior = (i128::from(inventory) - committed_prior_i128).max(0);
            let prior_inventory_shortfall = (i128::from(inventory) - committed_prior_i128).min(0);

            for prefix_index in lead_index..horizon {
                // Between RFQ/commitment events, cumulative RFQ quantity and
                // the inventory shortfall are constant while capacity grows.
                // Such intermediate prefixes cannot tighten the bound.
                if prefix_index > lead_index
                    && max_prefix_requests[prefix_index] == max_prefix_requests[prefix_index - 1]
                    && committed_by_lead[prefix_index] == 0
                {
                    continue;
                }
                let capacity_days = i128::try_from(prefix_index + 1)
                    .map_err(|_| SupplierMarket08Error::Overflow)?;
                let mut availability_base = i128::from(actual_capacity)
                    .checked_mul(capacity_days)
                    .ok_or(SupplierMarket08Error::Overflow)?;
                availability_base = availability_base
                    .checked_add(prior_inventory_shortfall)
                    .ok_or(SupplierMarket08Error::Overflow)?;
                if prefix_index > lead_index {
                    let committed_future =
                        committed_prefix[prefix_index + 1] - committed_prefix[lead_time];
                    let future_inventory_shortfall = (inventory_after_prior
                        - i128::try_from(committed_future)
                            .map_err(|_| SupplierMarket08Error::Overflow)?)
                    .min(0);
                    availability_base = availability_base
                        .checked_add(future_inventory_shortfall)
                        .ok_or(SupplierMarket08Error::Overflow)?;
                }

                let max_prefix_request = max_prefix_requests[prefix_index];
                let price_within = |prefix_quantity: u64| -> Result<bool, SupplierMarket08Error> {
                    let available = availability_base
                        .checked_sub(i128::from(prefix_quantity))
                        .ok_or(SupplierMarket08Error::Overflow)?;
                    let available =
                        i64::try_from(available).map_err(|_| SupplierMarket08Error::Overflow)?;
                    match offer_price(
                        base_microcredits,
                        discount_ppb,
                        available,
                        u32::try_from(lead_time).map_err(|_| SupplierMarket08Error::Overflow)?,
                        actual_capacity,
                    ) {
                        Ok(price) => Ok(price <= *reserve),
                        // A negative mathematical price is below every valid
                        // non-negative reserve. The equation itself remains
                        // the source of the comparison.
                        Err(SupplierMarket08Error::InvalidPriceParameters) => Ok(true),
                        Err(error) => Err(error),
                    }
                };

                if price_within(max_prefix_request)? {
                    raw_caps[prefix_index] = raw_caps[prefix_index].min(max_prefix_request);
                    continue;
                }
                if !price_within(0)? {
                    raw_caps[prefix_index] = 0;
                    continue;
                }
                let mut low = 0_u64;
                let mut high = max_prefix_request;
                while low < high {
                    let middle = low + (high - low).div_ceil(2);
                    if price_within(middle)? {
                        low = middle;
                    } else {
                        high = middle - 1;
                    }
                }
                raw_caps[prefix_index] = raw_caps[prefix_index].min(low);
            }
        }

        // A future prefix cap also bounds every earlier prefix because
        // cumulative offered quantity cannot decrease with lead time.
        let mut effective_caps = raw_caps;
        for index in (0..horizon.saturating_sub(1)).rev() {
            effective_caps[index] = effective_caps[index].min(effective_caps[index + 1]);
        }

        let mut current_running = 0_u64;
        for lead_index in 0..horizon {
            let allowed_current_prefix =
                effective_caps[lead_index].saturating_sub(higher_prefix[lead_index]);
            let available_current = allowed_current_prefix.saturating_sub(current_running);
            let mut day_remaining = available_current;
            for index in &tier_indices {
                let request = requests[*index];
                if request.lead_time != lead_index + 1 {
                    continue;
                }
                let quantity = u64::from(request.quantity).min(day_remaining);
                adjusted[*index] =
                    u32::try_from(quantity).map_err(|_| SupplierMarket08Error::Overflow)?;
                day_remaining -= quantity;
                current_running = current_running
                    .checked_add(quantity)
                    .ok_or(SupplierMarket08Error::Overflow)?;
            }
        }
    }
    Ok(adjusted)
}

/**
 * Pairwise threshold-exclusion search around the tier prefix optimizer.
 *
 * Section 4.7.1 defines a winning subset. At each lead time, excluding all
 * RFQs up to a reserve threshold can let higher-reserve RFQs remain eligible.
 * This search evaluates those nested exclusions individually and in pairs
 * across distinct lead times, retaining only improvements in total q' or
 * earlier-due quantity priority.
 *
 * This is a deterministic bounded local search, not an exhaustive global
 * optimizer. An optimum that requires simultaneous exclusions across three
 * or more distinct lead times may still be missed.
 */
pub fn select_winning_reserve_price_quantities(
    requests: &[ReservePriceRequest],
    actual_capacity: u32,
    inventory: u64,
    committed_by_lead: &[u64],
    base_microcredits: i64,
    discount_ppb: u32,
) -> Result<Vec<u32>, SupplierMarket08Error> {
    let mut selected = requests.to_vec();
    let mut tiers = requests
        .iter()
        .map(|request| request.reputation_ppm)
        .collect::<Vec<_>>();
    tiers.sort_unstable_by(|left, right| right.cmp(left));
    tiers.dedup();

    for tier in tiers {
        loop {
            let current = optimize_reserve_price_quantities(
                &selected,
                actual_capacity,
                inventory,
                committed_by_lead,
                base_microcredits,
                discount_ppb,
            )?;
            let current_total = requests
                .iter()
                .enumerate()
                .filter(|(_, request)| request.reputation_ppm == tier)
                .try_fold(0_u64, |sum, (index, _)| {
                    sum.checked_add(u64::from(current[index]))
                        .ok_or(SupplierMarket08Error::Overflow)
                })?;
            let maximum_current_total = selected
                .iter()
                .filter(|request| request.reputation_ppm == tier)
                .try_fold(0_u64, |sum, request| {
                    sum.checked_add(u64::from(request.quantity))
                        .ok_or(SupplierMarket08Error::Overflow)
                })?;
            if current_total >= maximum_current_total {
                break;
            }

            let mut priority_indices = requests
                .iter()
                .enumerate()
                .filter_map(|(index, request)| {
                    (request.reputation_ppm == tier).then_some(index)
                })
                .collect::<Vec<_>>();
            priority_indices.sort_by_key(|index| (requests[*index].lead_time, *index));
            let current_priority = priority_indices
                .iter()
                .map(|index| current[*index])
                .collect::<Vec<_>>();

            // Each candidate is a cumulative low-reserve exclusion at one
            // lead time. Considering every threshold also permits excluding
            // multiple reserve classes at that lead time in one step.
            let mut candidate_groups = Vec::new();
            for lead_time in 1..=committed_by_lead.len() {
                let mut reserve_levels = selected
                    .iter()
                    .filter(|request| {
                        request.reputation_ppm == tier
                            && request.lead_time == lead_time
                            && request.quantity > 0
                    })
                    .filter_map(|request| request.max_unit_price.filter(|price| *price > 0))
                    .collect::<Vec<_>>();
                reserve_levels.sort_unstable();
                reserve_levels.dedup();

                for reserve_threshold in reserve_levels {
                    let group = selected
                        .iter()
                        .enumerate()
                        .filter_map(|(index, request)| {
                            (request.reputation_ppm == tier
                                && request.lead_time == lead_time
                                && request.quantity > 0
                                && request
                                    .max_unit_price
                                    .is_some_and(|price| price > 0 && price <= reserve_threshold))
                            .then_some(index)
                        })
                        .collect::<Vec<_>>();
                    if !group.is_empty() {
                        candidate_groups.push((lead_time, group));
                    }
                }
            }

            let mut exclusion_sets = candidate_groups
                .iter()
                .map(|(_, group)| group.clone())
                .collect::<Vec<_>>();
            for left in 0..candidate_groups.len() {
                for right in left + 1..candidate_groups.len() {
                    if candidate_groups[left].0 == candidate_groups[right].0 {
                        continue;
                    }
                    let mut combined = candidate_groups[left].1.clone();
                    combined.extend(candidate_groups[right].1.iter().copied());
                    combined.sort_unstable();
                    combined.dedup();
                    exclusion_sets.push(combined);
                }
            }
            exclusion_sets.sort_unstable();
            exclusion_sets.dedup();

            let mut best: Option<(u64, Vec<u32>, Vec<ReservePriceRequest>)> = None;
            for exclusion in exclusion_sets {
                let mut trial = selected.clone();
                for index in exclusion {
                    trial[index].quantity = 0;
                    trial[index].max_unit_price = None;
                }
                let trial_adjusted = optimize_reserve_price_quantities(
                    &trial,
                    actual_capacity,
                    inventory,
                    committed_by_lead,
                    base_microcredits,
                    discount_ppb,
                )?;
                let trial_total = requests
                    .iter()
                    .enumerate()
                    .filter(|(_, request)| request.reputation_ppm == tier)
                    .try_fold(0_u64, |sum, (index, _)| {
                        sum.checked_add(u64::from(trial_adjusted[index]))
                            .ok_or(SupplierMarket08Error::Overflow)
                    })?;
                let trial_priority = priority_indices
                    .iter()
                    .map(|index| trial_adjusted[*index])
                    .collect::<Vec<_>>();
                let improves_current = trial_total > current_total
                    || (trial_total == current_total
                        && trial_priority.as_slice() > current_priority.as_slice());
                let improves_best = best.as_ref().is_none_or(
                    |(best_total, best_priority, _)| {
                        trial_total > *best_total
                            || (trial_total == *best_total
                                && trial_priority.as_slice() > best_priority.as_slice())
                    },
                );
                if improves_current && improves_best {
                    best = Some((trial_total, trial_priority, trial));
                }
            }

            let Some((_, _, best_selection)) = best else {
                break;
            };
            selected = best_selection;
        }
    }

    optimize_reserve_price_quantities(
        &selected,
        actual_capacity,
        inventory,
        committed_by_lead,
        base_microcredits,
        discount_ppb,
    )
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

/// The three distinct quantities in the supplier RFQ offer pipeline:
/// original request (q_r), reserve-price-adjusted request (q'_r), and,
/// when capacity conflict creates a partial offer, the on-date partial
/// quantity (q_r^partial). This model is independent of the provisional
/// Equations (11)-(14) pricing transcription.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SupplierRfqQuantityStages {
    pub requested: u32,
    pub reserve_adjusted: u32,
    /// Set only when the RFQ receives a capacity-limited on-date partial offer.
    pub capacity_partial: Option<u32>,
}

impl SupplierRfqQuantityStages {
    /// Validate stage ordering and return the quantity for an earliest-complete
    /// alternative. Such an alternative is eligible only when capacity, rather
    /// than the reserve-price constraint alone, reduced the on-date offer.
    fn validate(self) -> Result<(), SupplierMarket08Error> {
        if self.reserve_adjusted > self.requested
            || self
                .capacity_partial
                .is_some_and(|quantity| quantity > self.reserve_adjusted)
        {
            return Err(SupplierMarket08Error::InvalidQuantityStages);
        }
        Ok(())
    }

    pub fn earliest_complete_quantity(self) -> Result<Option<u32>, SupplierMarket08Error> {
        self.validate()?;
        Ok(match self.capacity_partial {
            Some(partial) if partial < self.reserve_adjusted => Some(self.reserve_adjusted),
            _ => None,
        })
    }

    /// Reputation exposure is the greatest of the capacity-limited partial
    /// offer, the accepted complete quantity (if any), and 20% of q'_r.
    pub fn reputation_exposure(
        self,
        accepted_complete_quantity: Option<u32>,
    ) -> Result<u32, SupplierMarket08Error> {
        self.validate()?;
        if accepted_complete_quantity.is_some_and(|quantity| quantity > self.reserve_adjusted) {
            return Err(SupplierMarket08Error::InvalidQuantityStages);
        }
        Ok(self
            .capacity_partial
            .unwrap_or(0)
            .max(accepted_complete_quantity.unwrap_or(0))
            .max(self.reserve_adjusted / 5))
    }
}

/// A capacity-scheduler request. For Equation (24), quantity is the pre-conflict
/// q'_r; for earliest-complete scheduling, quantity is the additional remainder
/// q'_r - x_r beyond the already reserved OnDate partial.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PartialOfferRequest {
    pub quantity: u32,
    pub reputation_ppm: u32,
    pub due_day: u32,
}

/// Segment tree for suffix capacity updates used by the project-level
/// fork-derived fallback. Each leaf is the remaining cumulative budget for
/// one due day; allocating one unit to day d subtracts one from every day >= d.
struct RangeAddMinTree {
    len: usize,
    minimum: Vec<i128>,
    lazy: Vec<i128>,
}

impl RangeAddMinTree {
    fn new(values: &[u64]) -> Result<Self, SupplierMarket08Error> {
        if values.is_empty() {
            return Err(SupplierMarket08Error::InvalidHorizon);
        }
        let len = values.len();
        let tree_size = len.checked_mul(4).ok_or(SupplierMarket08Error::Overflow)?;
        let mut tree = Self {
            len,
            minimum: vec![0; tree_size],
            lazy: vec![0; tree_size],
        };
        tree.build(1, 0, len - 1, values)?;
        Ok(tree)
    }

    fn build(
        &mut self,
        node: usize,
        left: usize,
        right: usize,
        values: &[u64],
    ) -> Result<(), SupplierMarket08Error> {
        if left == right {
            self.minimum[node] = i128::from(values[left]);
            return Ok(());
        }
        let middle = left + (right - left) / 2;
        self.build(node * 2, left, middle, values)?;
        self.build(node * 2 + 1, middle + 1, right, values)?;
        self.minimum[node] = self.minimum[node * 2].min(self.minimum[node * 2 + 1]);
        Ok(())
    }

    fn apply(&mut self, node: usize, delta: i128) -> Result<(), SupplierMarket08Error> {
        self.minimum[node] = self.minimum[node]
            .checked_add(delta)
            .ok_or(SupplierMarket08Error::Overflow)?;
        self.lazy[node] = self.lazy[node]
            .checked_add(delta)
            .ok_or(SupplierMarket08Error::Overflow)?;
        Ok(())
    }

    fn push(&mut self, node: usize) -> Result<(), SupplierMarket08Error> {
        let delta = self.lazy[node];
        if delta != 0 {
            self.apply(node * 2, delta)?;
            self.apply(node * 2 + 1, delta)?;
            self.lazy[node] = 0;
        }
        Ok(())
    }

    fn add(&mut self, start: usize, end: usize, delta: i128) -> Result<(), SupplierMarket08Error> {
        if start > end || end >= self.len {
            return Err(SupplierMarket08Error::InvalidHorizon);
        }
        self.add_inner(1, 0, self.len - 1, start, end, delta)
    }

    fn add_inner(
        &mut self,
        node: usize,
        left: usize,
        right: usize,
        start: usize,
        end: usize,
        delta: i128,
    ) -> Result<(), SupplierMarket08Error> {
        if start <= left && right <= end {
            return self.apply(node, delta);
        }
        self.push(node)?;
        let middle = left + (right - left) / 2;
        if start <= middle {
            self.add_inner(node * 2, left, middle, start, end, delta)?;
        }
        if end > middle {
            self.add_inner(node * 2 + 1, middle + 1, right, start, end, delta)?;
        }
        self.minimum[node] = self.minimum[node * 2].min(self.minimum[node * 2 + 1]);
        Ok(())
    }

    fn minimum(&mut self, start: usize, end: usize) -> Result<i128, SupplierMarket08Error> {
        if start > end || end >= self.len {
            return Err(SupplierMarket08Error::InvalidHorizon);
        }
        self.minimum_inner(1, 0, self.len - 1, start, end)
    }

    fn minimum_inner(
        &mut self,
        node: usize,
        left: usize,
        right: usize,
        start: usize,
        end: usize,
    ) -> Result<i128, SupplierMarket08Error> {
        if start <= left && right <= end {
            return Ok(self.minimum[node]);
        }
        self.push(node)?;
        let middle = left + (right - left) / 2;
        let mut result = i128::MAX;
        if start <= middle {
            result = result.min(self.minimum_inner(node * 2, left, middle, start, end)?);
        }
        if end > middle {
            result = result.min(self.minimum_inner(node * 2 + 1, middle + 1, right, start, end)?);
        }
        Ok(result)
    }
}

#[derive(Clone, Debug)]
struct AllocationCandidate {
    numerator: u128,
    denominator: u128,
    due_day: u32,
    id: String,
    index: usize,
}

impl PartialEq for AllocationCandidate {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl Eq for AllocationCandidate {}

impl PartialOrd for AllocationCandidate {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn same_allocation_score(left: &AllocationCandidate, right: &AllocationCandidate) -> bool {
    left.numerator * right.denominator == right.numerator * left.denominator
}

fn tie_precedes(left: &AllocationCandidate, right: &AllocationCandidate) -> bool {
    (left.due_day, &left.id, left.index) < (right.due_day, &right.id, right.index)
}

impl Ord for AllocationCandidate {
    fn cmp(&self, other: &Self) -> Ordering {
        // BinaryHeap is a max-heap. Reverse the exact rational comparison so
        // the smallest next allocation score is popped first.
        (other.numerator * self.denominator)
            .cmp(&(self.numerator * other.denominator))
            .then_with(|| other.due_day.cmp(&self.due_day))
            .then_with(|| other.id.cmp(&self.id))
            .then_with(|| other.index.cmp(&self.index))
    }
}

/// Project-level fallback for the irreducible 2008 capacity-allocation
/// ambiguity, derived narrowly from rekrevs/tacscm-challenge v1.1 §10.6.
///
/// Mapping: request.quantity is the 2008 reserve-adjusted quantity q'_r;
/// due_day is its requested shipment day; each cumulative_budgets[t] is B(t),
/// the remaining cumulative supply after existing commitments. An allocation
/// is feasible only if every cumulative due-date constraint remains satisfied.
/// The priority is the fork's exact weighted progressive-filling score
/// (x_r + 1)/(q'_r * rho_r^3).
///
/// This does not import the fork's posted-price rule, price eligibility,
/// capacity arithmetic/rounding, batch protocol, or random tie rank. Exact
/// ties use earlier due day and then stable RFQ id as a local deterministic
/// tie-break; that tie-break is not stated by either source.
pub fn allocate_cumulative_budget_fork_fallback(
    requests: &[AllocationRequest],
    cumulative_budgets: &[u64],
) -> Result<Vec<u32>, SupplierMarket08Error> {
    let mut allocations = vec![0_u32; requests.len()];
    if requests.is_empty() {
        return Ok(allocations);
    }
    if cumulative_budgets.is_empty() {
        return Err(SupplierMarket08Error::InvalidHorizon);
    }
    let mut denominators = Vec::with_capacity(requests.len());
    for request in requests {
        if request.due_day as usize >= cumulative_budgets.len() {
            return Err(SupplierMarket08Error::InvalidHorizon);
        }
        if request.reputation_ppm == 0 || request.reputation_ppm > 1_000_000 {
            return Err(SupplierMarket08Error::InvalidReputation);
        }
        let reputation_cube = u128::from(request.reputation_ppm)
            .checked_pow(3)
            .ok_or(SupplierMarket08Error::Overflow)?;
        let denominator = u128::from(request.quantity)
            .checked_mul(reputation_cube)
            .ok_or(SupplierMarket08Error::Overflow)?;
        denominators.push(denominator);
    }

    let mut remaining = RangeAddMinTree::new(cumulative_budgets)?;
    let mut candidates = BinaryHeap::with_capacity(requests.len());
    for (index, request) in requests.iter().enumerate() {
        if request.quantity > 0 {
            candidates.push(AllocationCandidate {
                numerator: 1,
                denominator: denominators[index],
                due_day: request.due_day,
                id: request.id.clone(),
                index,
            });
        }
    }

    while let Some(top) = candidates.peek().cloned() {
        // Candidates with the same exact score are the next items in the
        // progressive-filling order. Grant one unit to each in tie order as a
        // group; this is equivalent to popping them one at a time, but avoids
        // rescanning the heap between equal-score requests.
        let mut tied = Vec::new();
        while candidates
            .peek()
            .is_some_and(|candidate| same_allocation_score(candidate, &top))
        {
            tied.push(candidates.pop().expect("peeked candidate exists"));
        }

        if tied.len() > 1 {
            let first = &tied[0];
            if tied.iter().all(|candidate| {
                candidate.due_day == first.due_day && candidate.denominator == first.denominator
            }) {
                // Equal-score requests with the same due day and denominator
                // remain tied after every full round. Batch only rounds whose
                // next score stays strictly ahead of the next outside candidate.
                let due = first.due_day as usize;
                let headroom = remaining.minimum(due, cumulative_budgets.len() - 1)?;
                if headroom > 0 {
                    let group_size =
                        i128::try_from(tied.len()).map_err(|_| SupplierMarket08Error::Overflow)?;
                    let min_request_remaining = tied
                        .iter()
                        .map(|candidate| {
                            requests[candidate.index].quantity - allocations[candidate.index]
                        })
                        .min()
                        .unwrap_or(0);
                    let rounds_by_capacity = headroom / group_size;
                    let mut rounds_by_priority = u128::MAX;
                    if let Some(next) = candidates.peek() {
                        let threshold = next
                            .numerator
                            .checked_mul(first.denominator)
                            .ok_or(SupplierMarket08Error::Overflow)?;
                        let quotient = threshold / next.denominator;
                        let remainder = threshold % next.denominator;
                        let last_strict_numerator = if remainder == 0 {
                            quotient.saturating_sub(1)
                        } else {
                            quotient
                        };
                        rounds_by_priority = last_strict_numerator.saturating_sub(first.numerator);
                    }
                    let rounds = u128::try_from(rounds_by_capacity)
                        .map_err(|_| SupplierMarket08Error::Overflow)?
                        .min(u128::from(min_request_remaining))
                        .min(rounds_by_priority);
                    if rounds > 0 {
                        let rounds =
                            u32::try_from(rounds).map_err(|_| SupplierMarket08Error::Overflow)?;
                        for candidate in &tied {
                            let index = candidate.index;
                            allocations[index] = allocations[index]
                                .checked_add(rounds)
                                .ok_or(SupplierMarket08Error::Overflow)?;
                        }
                        let total = i128::from(rounds)
                            .checked_mul(group_size)
                            .ok_or(SupplierMarket08Error::Overflow)?;
                        remaining.add(due, cumulative_budgets.len() - 1, -total)?;

                        for candidate in tied {
                            let index = candidate.index;
                            if allocations[index] < requests[index].quantity {
                                candidates.push(AllocationCandidate {
                                    numerator: u128::from(allocations[index]) + 1,
                                    denominator: denominators[index],
                                    due_day: requests[index].due_day,
                                    id: requests[index].id.clone(),
                                    index,
                                });
                            }
                        }
                        continue;
                    }
                }
            }

            for candidate in tied {
                let index = candidate.index;
                let due = requests[index].due_day as usize;
                // Capacity only decreases during this pass. Once a request's
                // next unit is infeasible, it cannot become feasible later.
                if remaining.minimum(due, cumulative_budgets.len() - 1)? <= 0 {
                    continue;
                }
                allocations[index] = allocations[index]
                    .checked_add(1)
                    .ok_or(SupplierMarket08Error::Overflow)?;
                remaining.add(due, cumulative_budgets.len() - 1, -1)?;
                if allocations[index] < requests[index].quantity {
                    candidates.push(AllocationCandidate {
                        numerator: u128::from(allocations[index]) + 1,
                        denominator: denominators[index],
                        due_day: requests[index].due_day,
                        id: requests[index].id.clone(),
                        index,
                    });
                }
            }
            continue;
        }

        let candidate = tied.pop().expect("top candidate was collected");
        let index = candidate.index;
        let due = requests[index].due_day as usize;
        let headroom = remaining.minimum(due, cumulative_budgets.len() - 1)?;
        if headroom <= 0 {
            continue;
        }

        let request_remaining = requests[index].quantity - allocations[index];
        let mut priority_limit = u128::from(request_remaining);
        if let Some(next) = candidates.peek() {
            // The current request remains ahead of the next candidate until
            // its next score crosses that candidate's score. Include equality
            // only when this request wins the local deterministic tie-break.
            let threshold = next
                .numerator
                .checked_mul(candidate.denominator)
                .ok_or(SupplierMarket08Error::Overflow)?;
            let quotient = threshold / next.denominator;
            let remainder = threshold % next.denominator;
            let last_allowed_numerator = if tie_precedes(&candidate, next) || remainder != 0 {
                quotient
            } else {
                quotient.saturating_sub(1)
            };
            priority_limit = last_allowed_numerator.saturating_sub(u128::from(allocations[index]));
        }

        let batch = u128::from(request_remaining)
            .min(u128::try_from(headroom).map_err(|_| SupplierMarket08Error::Overflow)?)
            .min(priority_limit);
        debug_assert!(batch > 0);
        let batch = u32::try_from(batch).map_err(|_| SupplierMarket08Error::Overflow)?;
        allocations[index] = allocations[index]
            .checked_add(batch)
            .ok_or(SupplierMarket08Error::Overflow)?;
        remaining.add(due, cumulative_budgets.len() - 1, -i128::from(batch))?;

        if allocations[index] < requests[index].quantity {
            candidates.push(AllocationCandidate {
                numerator: u128::from(allocations[index]) + 1,
                denominator: denominators[index],
                due_day: requests[index].due_day,
                id: requests[index].id.clone(),
                index,
            });
        }
    }
    Ok(allocations)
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
        if let Some((last_reputation, indices)) = tiers.last_mut()
            && *last_reputation == reputation
        {
            indices.push(index);
            continue;
        }
        tiers.push((reputation, vec![index]));
    }

    for (day_index, daily_capacity) in daily_available_capacity.iter().enumerate() {
        let day_offset = u32::try_from(day_index).map_err(|_| SupplierMarket08Error::Overflow)?;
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
                    let count =
                        usize::try_from(available).map_err(|_| SupplierMarket08Error::Overflow)?;
                    for index in active.iter().take(count) {
                        remaining[*index] -= 1;
                        available -= 1;
                        if remaining[*index] == 0 {
                            completed[*index] = Some(requests[*index].due_day.max(delivery_day));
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
                            completed[*index] = Some(requests[*index].due_day.max(delivery_day));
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

/// Convert cumulative capacity limits into non-negative daily capacity
/// buckets for earliest-complete scheduling. `cumulative_budgets` is the
/// cumulative capacity remaining after existing commitments; `reserved_by_due_day`
/// contains the on-date offers already allocated by due date. A suffix minimum
/// reserves enough capacity for every later due-date constraint. The returned
/// buckets are indexed from `first_due_day` and sum to the cumulative
/// capacity that can safely be consumed by complete alternatives.
pub fn residual_daily_capacity(
    cumulative_budgets: &[u64],
    reserved_by_due_day: &[u64],
    first_due_day: usize,
) -> Result<Vec<u64>, SupplierMarket08Error> {
    if cumulative_budgets.len() != reserved_by_due_day.len()
        || first_due_day > cumulative_budgets.len()
    {
        return Err(SupplierMarket08Error::InvalidHorizon);
    }

    let mut cumulative_reserved = 0_u128;
    let mut residual_by_due_day = vec![0_u64; cumulative_budgets.len()];
    for day in first_due_day..cumulative_budgets.len() {
        cumulative_reserved = cumulative_reserved
            .checked_add(u128::from(reserved_by_due_day[day]))
            .ok_or(SupplierMarket08Error::Overflow)?;
        let residual = u128::from(cumulative_budgets[day]).saturating_sub(cumulative_reserved);
        residual_by_due_day[day] =
            u64::try_from(residual).map_err(|_| SupplierMarket08Error::Overflow)?;
    }

    let mut cumulative_available = vec![0_u64; cumulative_budgets.len()];
    let mut suffix_minimum = u64::MAX;
    for day in (first_due_day..cumulative_budgets.len()).rev() {
        suffix_minimum = suffix_minimum.min(residual_by_due_day[day]);
        cumulative_available[day] = suffix_minimum;
    }

    let mut previous = 0_u64;
    let mut daily = Vec::with_capacity(cumulative_budgets.len() - first_due_day);
    for cumulative in cumulative_available.iter().skip(first_due_day) {
        let available = cumulative
            .checked_sub(previous)
            .ok_or(SupplierMarket08Error::Overflow)?;
        daily.push(available);
        previous = *cumulative;
    }
    Ok(daily)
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
        PartialOfferRequest, ReservePriceRequest, SupplierRfqQuantityStages, allocate_conflict_set,
        allocate_cumulative_budget_fork_fallback, available_capacity,
        candidate_price_available_capacity, cumulative_willing_supply_by_due_offset,
        earliest_complete_days, expected_capacity, free_capacity, offer_price,
        optimize_reserve_price_quantities, reputation_ppm, residual_daily_capacity,
        select_winning_reserve_price_quantities, willing_capacity, willingness_factor_ppm,
    };
    use crate::arithmetic::AllocationRequest;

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
    fn cumulative_supply_uses_the_production_day_before_the_due_day() {
        let expected = expected_capacity(450, 550, 3).unwrap();
        assert_eq!(
            cumulative_willing_supply_by_due_offset(100, &expected, 20, 5_000).unwrap(),
            vec![100, 100, 551, 1_003]
        );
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
    fn cumulative_budget_suffix_min_matches_equation_seven_with_next_day_reservations() {
        let expected_capacity = [0, 50_000, 60_000, 70_000, 80_000];
        let cumulative_supply =
            cumulative_willing_supply_by_due_offset(100, &expected_capacity, 20, 0).unwrap();
        assert_eq!(cumulative_supply, vec![100, 100, 150, 210, 280]);

        // Existing orders due on d+1, d+2, d+3, and d+4 are 30, 20,
        // 70, and 40 units respectively. The cumulative commitment prefixes
        // are therefore 30, 50, 120, 160, and 160.
        let cumulative_committed = [0_u32, 30, 50, 120, 160];
        let budgets = cumulative_supply
            .iter()
            .zip(cumulative_committed)
            .map(|(supply, committed)| supply.saturating_sub(u64::from(committed)))
            .collect::<Vec<_>>();
        let suffix_minimum = (2..budgets.len())
            .map(|index| *budgets[index..].iter().min().unwrap())
            .collect::<Vec<_>>();
        assert_eq!(suffix_minimum, vec![90, 90, 120]);

        // For this mapping, Equation (7)'s I is interpreted as divertable
        // inventory after reserving d+1: 100 physical - 30 committed units.
        let free_capacity = [30_000_i64, -10_000, 30_000, 80_000];
        let equation_seven = (1..=3)
            .map(|lead_time| available_capacity(70_000, &free_capacity, lead_time).unwrap() / 1_000)
            .collect::<Vec<_>>();
        assert_eq!(equation_seven, vec![90, 90, 120]);
    }

    #[test]
    fn candidate_pricing_availability_uses_actual_capacity_and_future_commitments() {
        assert_eq!(
            candidate_price_available_capacity(100, 100, &[0, 0], &[0, 0], 1).unwrap(),
            100
        );
        assert_eq!(
            candidate_price_available_capacity(100, 100, &[0, 0], &[150, 0], 1).unwrap(),
            50
        );
        assert_eq!(
            candidate_price_available_capacity(100, 100, &[0, 150], &[0, 0], 1).unwrap(),
            50
        );
        assert_eq!(
            candidate_price_available_capacity(100, 100, &[0, 0], &[0, 250], 1).unwrap(),
            50
        );
    }

    #[test]
    fn offer_price_matches_equation_ten_for_positive_and_negative_availability() {
        let base = 100_000_000;
        let discount = 500_000_000;
        assert_eq!(
            offer_price(base, discount, 200, 1, 200).unwrap(),
            50_000_000
        );
        assert_eq!(
            offer_price(base, discount, 100, 1, 200).unwrap(),
            75_000_000
        );
        assert_eq!(offer_price(base, discount, 0, 1, 200).unwrap(), 100_000_000);
        assert_eq!(
            offer_price(base, discount, -100, 1, 200).unwrap(),
            125_000_000
        );
    }

    #[test]
    fn reserve_price_optimizer_solves_joint_prefix_constraints_and_prefers_earlier_due_dates() {
        let requests = [
            ReservePriceRequest {
                quantity: 100,
                reputation_ppm: 1_000_000,
                lead_time: 1,
                max_unit_price: Some(80),
            },
            ReservePriceRequest {
                quantity: 100,
                reputation_ppm: 1_000_000,
                lead_time: 2,
                max_unit_price: Some(70),
            },
        ];
        assert_eq!(
            optimize_reserve_price_quantities(&requests, 100, 0, &[0, 0, 0], 100, 500_000_000,)
                .unwrap(),
            vec![61, 21]
        );
    }

    #[test]
    fn reserve_price_optimizer_matches_exhaustive_small_integer_oracle() {
        // The oracle enumerates every integer quantity vector and checks the
        // reserve-price constraints directly. The optimized vector must
        // maximize total quantity; equal totals prefer earlier due dates.
        let requests = [
            ReservePriceRequest {
                quantity: 3,
                reputation_ppm: 1_000_000,
                lead_time: 1,
                max_unit_price: Some(60_000_000),
            },
            ReservePriceRequest {
                quantity: 3,
                reputation_ppm: 1_000_000,
                lead_time: 2,
                max_unit_price: Some(60_000_000),
            },
            ReservePriceRequest {
                quantity: 3,
                reputation_ppm: 1_000_000,
                lead_time: 2,
                max_unit_price: Some(70_000_000),
            },
        ];
        let actual_capacity = 10;
        let inventory = 0;
        let committed_by_lead = [1, 0];
        let base_microcredits = 100_000_000;
        let discount_ppb = 500_000_000;

        let optimized = optimize_reserve_price_quantities(
            &requests,
            actual_capacity,
            inventory,
            &committed_by_lead,
            base_microcredits,
            discount_ppb,
        )
        .unwrap();

        let mut best: Option<(u64, Vec<u32>)> = None;
        for first in 0..=requests[0].quantity {
            for second in 0..=requests[1].quantity {
                for third in 0..=requests[2].quantity {
                    let quantities = vec![first, second, third];
                    let rfq_by_lead = [u64::from(first), u64::from(second) + u64::from(third)];
                    let feasible = requests.iter().zip(&quantities).all(|(request, _)| {
                        let Some(reserve) = request.max_unit_price.filter(|price| *price > 0)
                        else {
                            return true;
                        };
                        let available = candidate_price_available_capacity(
                            actual_capacity,
                            inventory,
                            &rfq_by_lead,
                            &committed_by_lead,
                            request.lead_time,
                        )
                        .unwrap();
                        offer_price(
                            base_microcredits,
                            discount_ppb,
                            available,
                            u32::try_from(request.lead_time).unwrap(),
                            actual_capacity,
                        )
                        .unwrap()
                            <= reserve
                    });
                    if !feasible {
                        continue;
                    }

                    let total = quantities.iter().map(|quantity| u64::from(*quantity)).sum();
                    let improves_best =
                        best.as_ref().is_none_or(|(best_total, best_quantities)| {
                            total > *best_total
                                || (total == *best_total && quantities > *best_quantities)
                        });
                    if improves_best {
                        best = Some((total, quantities));
                    }
                }
            }
        }

        let (_, oracle) = best.expect("zero quantities must be feasible for this fixture");
        assert_eq!(optimized, oracle);
        assert_eq!(optimized, vec![1, 2, 0]);
    }

    #[test]
    fn reserve_price_optimizer_keeps_reputation_tiers_independent() {
        let requests = [
            ReservePriceRequest {
                quantity: 100,
                reputation_ppm: 1_000_000,
                lead_time: 1,
                max_unit_price: Some(80),
            },
            ReservePriceRequest {
                quantity: 100,
                reputation_ppm: 900_000,
                lead_time: 1,
                max_unit_price: Some(90),
            },
        ];
        assert_eq!(
            optimize_reserve_price_quantities(&requests, 100, 0, &[0, 0], 100, 500_000_000,)
                .unwrap(),
            vec![61, 20]
        );
    }

    #[test]
    fn winning_set_selection_excludes_low_reserve_rfq_when_it_reduces_total_quantity() {
        let requests = [
            ReservePriceRequest {
                quantity: 100,
                reputation_ppm: 1_000_000,
                lead_time: 1,
                max_unit_price: Some(70),
            },
            ReservePriceRequest {
                quantity: 100,
                reputation_ppm: 1_000_000,
                lead_time: 1,
                max_unit_price: Some(95),
            },
        ];
        assert_eq!(
            select_winning_reserve_price_quantities(&requests, 100, 0, &[0, 0], 100, 500_000_000,)
                .unwrap(),
            vec![0, 90]
        );
    }

    #[test]
    fn winning_set_search_finds_cross_lead_pair_exclusion() {
        let requests = [
            ReservePriceRequest {
                quantity: 2,
                reputation_ppm: 1_000_000,
                lead_time: 1,
                max_unit_price: Some(100_000_000),
            },
            ReservePriceRequest {
                quantity: 4,
                reputation_ppm: 1_000_000,
                lead_time: 1,
                max_unit_price: Some(70_000_000),
            },
            ReservePriceRequest {
                quantity: 2,
                reputation_ppm: 1_000_000,
                lead_time: 2,
                max_unit_price: Some(60_000_000),
            },
            ReservePriceRequest {
                quantity: 3,
                reputation_ppm: 1_000_000,
                lead_time: 1,
                max_unit_price: Some(85_000_000),
            },
        ];

        // Excluding either the low-reserve day-1 group or the day-2 group
        // alone does not improve total q'. Excluding both permits the two
        // higher-reserve day-1 RFQs to receive all five units.
        assert_eq!(
            select_winning_reserve_price_quantities(
                &requests,
                10,
                1,
                &[2, 0],
                100_000_000,
                500_000_000,
            )
            .unwrap(),
            vec![2, 0, 0, 3]
        );
    }

    #[test]
    fn reserve_price_optimizer_includes_existing_commitments_and_unconstrained_probes() {
        let requests = [
            ReservePriceRequest {
                quantity: 100,
                reputation_ppm: 1_000_000,
                lead_time: 1,
                max_unit_price: Some(75),
            },
            ReservePriceRequest {
                quantity: 0,
                reputation_ppm: 1_000_000,
                lead_time: 1,
                max_unit_price: Some(0),
            },
        ];
        assert_eq!(
            optimize_reserve_price_quantities(&requests, 100, 0, &[50, 0], 100, 500_000_000,)
                .unwrap(),
            vec![0, 0]
        );
    }

    #[test]
    fn reserve_price_and_capacity_reductions_keep_separate_quantity_stages() {
        // The source prose states q'=120 for RFQ #8. Use a synthetic
        // capacity-stage quantity here; the conflicting Table 4 value is not
        // a regression expectation.
        let rfq_8 = SupplierRfqQuantityStages {
            requested: 1_000,
            reserve_adjusted: 120,
            capacity_partial: Some(80),
        };
        assert_eq!(rfq_8.earliest_complete_quantity().unwrap(), Some(120));

        // RFQ #7 is reduced to q'=520 by its reserve price alone. No
        // capacity-limited partial means it is not eligible for earliest-complete.
        let rfq_7 = SupplierRfqQuantityStages {
            requested: 600,
            reserve_adjusted: 520,
            capacity_partial: None,
        };
        assert_eq!(rfq_7.earliest_complete_quantity().unwrap(), None);

        // A capacity stage that leaves q' intact does not create an alternative.
        let no_capacity_reduction = SupplierRfqQuantityStages {
            requested: 600,
            reserve_adjusted: 520,
            capacity_partial: Some(520),
        };
        assert_eq!(
            no_capacity_reduction.earliest_complete_quantity().unwrap(),
            None
        );
    }

    #[test]
    fn reputation_exposure_uses_partial_complete_and_twenty_percent_maximum() {
        let rfq_8 = SupplierRfqQuantityStages {
            requested: 1_000,
            reserve_adjusted: 120,
            capacity_partial: Some(100),
        };
        assert_eq!(rfq_8.reputation_exposure(None).unwrap(), 100);
        assert_eq!(rfq_8.reputation_exposure(Some(120)).unwrap(), 120);
        assert_eq!(rfq_8.reputation_exposure(Some(80)).unwrap(), 100);

        let rfq_7 = SupplierRfqQuantityStages {
            requested: 600,
            reserve_adjusted: 520,
            capacity_partial: None,
        };
        assert_eq!(rfq_7.reputation_exposure(None).unwrap(), 104);
    }

    #[test]
    fn reputation_exposure_rejects_accepted_complete_quantity_above_q_prime() {
        let stages = SupplierRfqQuantityStages {
            requested: 1_000,
            reserve_adjusted: 120,
            capacity_partial: Some(100),
        };
        assert_eq!(
            stages.reputation_exposure(Some(121)),
            Err(super::SupplierMarket08Error::InvalidQuantityStages)
        );
    }

    #[test]
    fn quantity_stage_model_rejects_impossible_stage_ordering() {
        let reserve_exceeds_request = SupplierRfqQuantityStages {
            requested: 100,
            reserve_adjusted: 101,
            capacity_partial: None,
        };
        assert_eq!(
            reserve_exceeds_request.earliest_complete_quantity(),
            Err(super::SupplierMarket08Error::InvalidQuantityStages)
        );

        let partial_exceeds_reserve_adjusted = SupplierRfqQuantityStages {
            requested: 100,
            reserve_adjusted: 80,
            capacity_partial: Some(81),
        };
        assert_eq!(
            partial_exceeds_reserve_adjusted.earliest_complete_quantity(),
            Err(super::SupplierMarket08Error::InvalidQuantityStages)
        );
    }

    #[test]
    fn cumulative_budget_fallback_respects_later_due_date_bottlenecks() {
        let requests = [
            AllocationRequest {
                id: "agent-a/rfq-a".into(),
                quantity: 100,
                reputation_ppm: 1_000_000,
                due_day: 10,
            },
            AllocationRequest {
                id: "agent-b/rfq-b".into(),
                quantity: 100,
                reputation_ppm: 1_000_000,
                due_day: 11,
            },
        ];
        let mut budgets = vec![0_u64; 13];
        budgets[10] = 100;
        budgets[11] = 30;
        budgets[12] = 100;
        let allocated = allocate_cumulative_budget_fork_fallback(&requests, &budgets).unwrap();
        assert_eq!(
            allocated.iter().map(|value| u64::from(*value)).sum::<u64>(),
            30
        );
    }

    #[test]
    fn cumulative_budget_fallback_favors_higher_reputation() {
        let requests = [
            AllocationRequest {
                id: "agent-a/high-reputation".into(),
                quantity: 100,
                reputation_ppm: 1_000_000,
                due_day: 10,
            },
            AllocationRequest {
                id: "agent-b/low-reputation".into(),
                quantity: 100,
                reputation_ppm: 500_000,
                due_day: 10,
            },
        ];
        let mut budgets = vec![0_u64; 12];
        budgets[10] = 50;
        budgets[11] = 50;
        let allocated = allocate_cumulative_budget_fork_fallback(&requests, &budgets).unwrap();
        assert!(allocated[0] > allocated[1]);
        assert_eq!(allocated[0] + allocated[1], 50);
    }

    #[test]
    fn cumulative_budget_fallback_is_independent_of_input_order() {
        let first = [
            AllocationRequest {
                id: "agent-a/rfq-a".into(),
                quantity: 100,
                reputation_ppm: 1_000_000,
                due_day: 10,
            },
            AllocationRequest {
                id: "agent-b/rfq-b".into(),
                quantity: 200,
                reputation_ppm: 500_000,
                due_day: 11,
            },
            AllocationRequest {
                id: "agent-c/rfq-c".into(),
                quantity: 100,
                reputation_ppm: 900_000,
                due_day: 11,
            },
        ];
        let second = [first[2].clone(), first[0].clone(), first[1].clone()];
        let budgets = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 60, 60, 60];
        let first_alloc = allocate_cumulative_budget_fork_fallback(&first, &budgets).unwrap();
        let second_alloc = allocate_cumulative_budget_fork_fallback(&second, &budgets).unwrap();
        let first_by_id = first
            .iter()
            .zip(first_alloc)
            .map(|(r, q)| (r.id.clone(), q))
            .collect::<std::collections::BTreeMap<_, _>>();
        let second_by_id = second
            .iter()
            .zip(second_alloc)
            .map(|(r, q)| (r.id.clone(), q))
            .collect::<std::collections::BTreeMap<_, _>>();
        assert_eq!(first_by_id, second_by_id);
    }

    #[test]
    fn cumulative_budget_fallback_batches_equal_scores_only_before_next_priority() {
        let requests = [
            AllocationRequest {
                id: "agent-a/rfq-a".into(),
                quantity: 20,
                reputation_ppm: 1_000_000,
                due_day: 5,
            },
            AllocationRequest {
                id: "agent-b/rfq-b".into(),
                quantity: 40,
                reputation_ppm: 500_000,
                due_day: 2,
            },
            AllocationRequest {
                id: "agent-c/rfq-c".into(),
                quantity: 20,
                reputation_ppm: 1_000_000,
                due_day: 5,
            },
        ];
        let budgets = [0_u64, 17, 31, 72, 66, 19, 41, 54, 82, 69];

        let allocations = allocate_cumulative_budget_fork_fallback(&requests, &budgets).unwrap();
        assert_eq!(allocations, vec![9, 2, 8]);
    }

    #[test]
    fn cumulative_budget_fallback_matches_unit_step_reference() {
        let requests = [
            AllocationRequest {
                id: "agent-a/rfq-a".into(),
                quantity: 8,
                reputation_ppm: 1_000_000,
                due_day: 2,
            },
            AllocationRequest {
                id: "agent-e/rfq-e".into(),
                quantity: 8,
                reputation_ppm: 1_000_000,
                due_day: 2,
            },
            AllocationRequest {
                id: "agent-b/rfq-b".into(),
                quantity: 7,
                reputation_ppm: 1_000_000,
                due_day: 3,
            },
            AllocationRequest {
                id: "agent-c/rfq-c".into(),
                quantity: 10,
                reputation_ppm: 700_000,
                due_day: 3,
            },
            AllocationRequest {
                id: "agent-d/rfq-d".into(),
                quantity: 7,
                reputation_ppm: 900_000,
                due_day: 4,
            },
        ];
        let budgets = [0_u64, 0, 5, 8, 11, 12, 12];

        let actual = allocate_cumulative_budget_fork_fallback(&requests, &budgets).unwrap();
        let mut expected = vec![0_u32; requests.len()];
        let mut used = vec![0_u64; budgets.len()];
        loop {
            let mut best: Option<usize> = None;
            for index in 0..requests.len() {
                if expected[index] >= requests[index].quantity {
                    continue;
                }
                let due = requests[index].due_day as usize;
                if (due..budgets.len()).any(|day| used[day] >= budgets[day]) {
                    continue;
                }
                let Some(current) = best else {
                    best = Some(index);
                    continue;
                };
                let left = (u128::from(expected[index]) + 1)
                    * (u128::from(requests[current].quantity)
                        * u128::from(requests[current].reputation_ppm).pow(3));
                let right = (u128::from(expected[current]) + 1)
                    * (u128::from(requests[index].quantity)
                        * u128::from(requests[index].reputation_ppm).pow(3));
                let ordering = left
                    .cmp(&right)
                    .then_with(|| requests[index].due_day.cmp(&requests[current].due_day))
                    .then_with(|| requests[index].id.cmp(&requests[current].id));
                if ordering.is_lt() {
                    best = Some(index);
                }
            }
            let Some(index) = best else {
                break;
            };
            expected[index] += 1;
            for value in used.iter_mut().skip(requests[index].due_day as usize) {
                *value += 1;
            }
        }
        assert_eq!(actual, expected);
    }

    #[test]
    fn cumulative_budget_fallback_breaks_exact_ties_stably() {
        let first = [
            AllocationRequest {
                id: "agent-a/rfq-a".into(),
                quantity: 10,
                reputation_ppm: 1_000_000,
                due_day: 10,
            },
            AllocationRequest {
                id: "agent-b/rfq-b".into(),
                quantity: 10,
                reputation_ppm: 1_000_000,
                due_day: 10,
            },
        ];
        let second = [first[1].clone(), first[0].clone()];
        let mut budgets = vec![0_u64; 12];
        budgets[10] = 5;
        budgets[11] = 5;
        let a = allocate_cumulative_budget_fork_fallback(&first, &budgets).unwrap();
        let b = allocate_cumulative_budget_fork_fallback(&second, &budgets).unwrap();
        assert_eq!(a[0] + a[1], 5);
        assert_eq!(
            first
                .iter()
                .zip(a)
                .map(|(r, q)| (r.id.clone(), q))
                .collect::<std::collections::BTreeMap<_, _>>(),
            second
                .iter()
                .zip(b)
                .map(|(r, q)| (r.id.clone(), q))
                .collect::<std::collections::BTreeMap<_, _>>()
        );
    }

    #[test]
    fn conflict_set_allocation_uses_quantity_over_reputation_cubed_weights() {
        let requests = [
            PartialOfferRequest {
                quantity: 100,
                reputation_ppm: 1_000_000,
                due_day: 10,
            },
            PartialOfferRequest {
                quantity: 200,
                reputation_ppm: 500_000,
                due_day: 11,
            },
        ];
        assert_eq!(allocate_conflict_set(&requests, 60).unwrap(), vec![96, 144]);
    }

    #[test]
    fn residual_daily_capacity_reserves_on_date_offers_and_future_commitments() {
        let budgets = [0, 0, 10, 12, 15, 20];
        let on_date_reserved = [0, 0, 4, 2, 0, 0];
        assert_eq!(
            residual_daily_capacity(&budgets, &on_date_reserved, 2).unwrap(),
            vec![6, 0, 3, 5]
        );
    }

    #[test]
    fn complete_alternative_reserves_only_the_remainder_after_on_date_partial() {
        let cumulative_budgets = [0, 0, 5, 10, 15];
        let on_date_reserved = [0, 0, 5, 0, 0];
        let daily = residual_daily_capacity(&cumulative_budgets, &on_date_reserved, 2).unwrap();
        assert_eq!(daily, vec![0, 5, 5]);

        // The complete offer is for the full 10 units, but the OnDate offer
        // already reserves 5. Only the remaining 5 are scheduled on a later day.
        let completion_remainder = [PartialOfferRequest {
            quantity: 5,
            reputation_ppm: 1_000_000,
            due_day: 2,
        }];
        assert_eq!(
            earliest_complete_days(&completion_remainder, &daily, 2).unwrap(),
            vec![Some(3)]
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
