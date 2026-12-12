//! Surimi-specific daily supplier-capacity seasonality.
//!
//! This module is an adaptation layer for the kamaboko game. It does not
//! change the TAC SCM-08 profile or its underlying supplier-capacity dynamics.
//! NOAA monthly inventory indices are used as proxy seasonal factors for
//! frozen surimi; RM-017 uses its separate 2024 survey-port landing series.

/// One million represents a seasonal multiplier of 1.0.
pub const SEASON_SCALE_PPM: u32 = 1_000_000;
const DAYS_PER_YEAR: u32 = 365;
const MONTH_STARTS: [u32; 12] = [1, 32, 60, 91, 121, 152, 182, 213, 244, 274, 305, 335];

/// Monthly anchor multipliers in parts per million, January through December.
const POLLOCK_PPM: [u32; 12] = [
    975_000, 956_000, 1_040_000, 1_074_000, 1_064_000, 1_013_000, 938_000, 909_000,
    946_000, 1_044_000, 1_043_000, 999_000,
];
const OTHER_SURIMI_PPM: [u32; 12] = [
    965_000, 924_000, 957_000, 965_000, 990_000, 1_003_000, 1_002_000, 1_006_000,
    1_027_000, 1_084_000, 1_070_000, 1_008_000,
];
const RED_SEA_BREAM_PPM: [u32; 12] = [
    459_098, 712_908, 1_142_146, 1_974_495, 1_948_367, 1_381_026, 757_698, 809_953,
    694_246, 679_316, 791_291, 649_456,
];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SeasonalSeries {
    Pollock,
    OtherSurimi,
    RedSeaBream,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SeasonalError {
    InvalidDay,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SeasonalCapacityError {
    Seasonal(SeasonalError),
    Arithmetic(crate::arithmetic::ArithmeticError),
    Overflow,
}

impl From<SeasonalError> for SeasonalCapacityError {
    fn from(value: SeasonalError) -> Self {
        Self::Seasonal(value)
    }
}

/// Select the seasonal series assigned to a market raw-material identifier.
///
/// RM-001 is pollock; RM-002..RM-008 use the aggregated Other surimi series;
/// RM-017 is fresh red sea bream mince. Non-fish materials have no seasonal
/// adjustment in the current author-approved model.
#[must_use]
pub fn series_for_raw_material(raw_material_id: &str) -> Option<SeasonalSeries> {
    match raw_material_id {
        "RM-001" => Some(SeasonalSeries::Pollock),
        "RM-002" | "RM-003" | "RM-004" | "RM-005" | "RM-006" | "RM-007" | "RM-008" => {
            Some(SeasonalSeries::OtherSurimi)
        }
        "RM-017" => Some(SeasonalSeries::RedSeaBream),
        _ => None,
    }
}

/// Return the periodic-PCHIP seasonal multiplier for a 365-day game-year day.
///
/// Day 1 is January 1. Each monthly source value is an exact anchor on that
/// month's first day. The December-to-January segment is interpolated across
/// the year boundary. The result is rounded to the nearest ppm.
pub fn seasonal_factor_ppm(
    series: SeasonalSeries,
    day_of_year: u32,
) -> Result<u32, SeasonalError> {
    if !(1..=DAYS_PER_YEAR).contains(&day_of_year) {
        return Err(SeasonalError::InvalidDay);
    }
    let anchors = match series {
        SeasonalSeries::Pollock => &POLLOCK_PPM,
        SeasonalSeries::OtherSurimi => &OTHER_SURIMI_PPM,
        SeasonalSeries::RedSeaBream => &RED_SEA_BREAM_PPM,
    };
    Ok(periodic_pchip_ppm(anchors, day_of_year))
}

/// Apply the RM-specific multiplier to a milli-capacity value.
///
/// The returned value retains the engine's milli-unit capacity precision.
pub fn seasonally_adjusted_capacity_milli(
    raw_material_id: &str,
    day_of_year: u32,
    capacity_milli: u64,
) -> Result<Option<u64>, SeasonalCapacityError> {
    let Some(factor_ppm) = raw_material_seasonal_factor_ppm(raw_material_id, day_of_year)? else {
        return Ok(None);
    };
    let adjusted = crate::arithmetic::round_half_even(
        u128::from(capacity_milli) * u128::from(factor_ppm),
        u128::from(SEASON_SCALE_PPM),
    )
    .map_err(SeasonalCapacityError::Arithmetic)?;
    Ok(Some(u64::try_from(adjusted).map_err(|_| SeasonalCapacityError::Overflow)?))
}

/// Apply the RM-specific multiplier to an integer daily production capacity.
pub fn seasonally_adjusted_capacity(
    raw_material_id: &str,
    day_of_year: u32,
    capacity: u32,
) -> Result<Option<u32>, SeasonalCapacityError> {
    let adjusted = seasonally_adjusted_capacity_milli(
        raw_material_id,
        day_of_year,
        u64::from(capacity) * 1_000,
    )?;
    adjusted
        .map(|value| {
            crate::arithmetic::round_half_even(u128::from(value), 1_000)
                .map_err(SeasonalCapacityError::Arithmetic)
                .and_then(|rounded| {
                    u32::try_from(rounded).map_err(|_| SeasonalCapacityError::Overflow)
                })
        })
        .transpose()
}

/// Project TAC SCM-08 expected capacity, then apply the seasonal factor for
/// each corresponding calendar day. Index zero is the current game day.
pub fn seasonally_adjusted_expected_capacity_milli(
    raw_material_id: &str,
    current_day: u32,
    expected_capacity_milli: &[u64],
) -> Result<Vec<u64>, SeasonalCapacityError> {
    let mut adjusted = Vec::with_capacity(expected_capacity_milli.len());
    for (offset, capacity) in expected_capacity_milli.iter().copied().enumerate() {
        let day = current_day
            .checked_add(u32::try_from(offset).map_err(|_| SeasonalCapacityError::Overflow)?)
            .ok_or(SeasonalCapacityError::Overflow)?;
        if day > DAYS_PER_YEAR {
            return Err(SeasonalCapacityError::Seasonal(SeasonalError::InvalidDay));
        }
        adjusted.push(
            seasonally_adjusted_capacity_milli(raw_material_id, day, capacity)?
                .unwrap_or(capacity),
        );
    }
    Ok(adjusted)
}

/// Return the daily seasonal multiplier for an RM identifier, if applicable.
pub fn raw_material_seasonal_factor_ppm(
    raw_material_id: &str,
    day_of_year: u32,
) -> Result<Option<u32>, SeasonalError> {
    series_for_raw_material(raw_material_id)
        .map(|series| seasonal_factor_ppm(series, day_of_year))
        .transpose()
}

fn periodic_pchip_ppm(anchors: &[u32; 12], day: u32) -> u32 {
    let x = MONTH_STARTS;
    let y = anchors.map(|value| f64::from(value) / f64::from(SEASON_SCALE_PPM));
    let mut h = [0.0_f64; 12];
    let mut delta = [0.0_f64; 12];

    for index in 0..12 {
        let next = (index + 1) % 12;
        let next_x = if next == 0 { x[0] + DAYS_PER_YEAR } else { x[next] };
        h[index] = f64::from(next_x - x[index]);
        delta[index] = (y[next] - y[index]) / h[index];
    }

    let mut slope = [0.0_f64; 12];
    for index in 0..12 {
        let previous = (index + 11) % 12;
        let h_previous = h[previous];
        let h_next = h[index];
        let delta_previous = delta[previous];
        let delta_next = delta[index];

        // Fritsch-Carlson weighted harmonic mean. A sign change or flat
        // interval forces a zero derivative and prevents overshoot.
        if delta_previous * delta_next > 0.0 {
            let weight_previous = 2.0 * h_next + h_previous;
            let weight_next = h_next + 2.0 * h_previous;
            slope[index] = (weight_previous + weight_next)
                / (weight_previous / delta_previous + weight_next / delta_next);
        }
    }

    let segment = (0..12)
        .find(|index| {
            let next_x = if *index == 11 {
                x[0] + DAYS_PER_YEAR
            } else {
                x[index + 1]
            };
            day >= x[*index] && day < next_x
        })
        .unwrap_or(11);
    let next = (segment + 1) % 12;
    let left_x = x[segment];
    let right_x = if next == 0 {
        x[0] + DAYS_PER_YEAR
    } else {
        x[next]
    };
    let day_x = if day < left_x { day + DAYS_PER_YEAR } else { day };
    let interval = f64::from(right_x - left_x);
    let t = f64::from(day_x - left_x) / interval;
    let t2 = t * t;
    let t3 = t2 * t;

    let h00 = 2.0 * t3 - 3.0 * t2 + 1.0;
    let h10 = t3 - 2.0 * t2 + t;
    let h01 = -2.0 * t3 + 3.0 * t2;
    let h11 = t3 - t2;
    let value = h00 * y[segment]
        + h10 * interval * slope[segment]
        + h01 * y[next]
        + h11 * interval * slope[next];

    (value * f64::from(SEASON_SCALE_PPM)).round() as u32
}

#[cfg(test)]
mod tests {
    use super::{
        MONTH_STARTS, OTHER_SURIMI_PPM, POLLOCK_PPM, RED_SEA_BREAM_PPM, SeasonalError,
        SeasonalSeries, raw_material_seasonal_factor_ppm, seasonal_factor_ppm,
        seasonally_adjusted_capacity, seasonally_adjusted_capacity_milli,
        seasonally_adjusted_expected_capacity_milli, series_for_raw_material,
    };

    #[test]
    fn monthly_anchor_values_are_preserved_exactly() {
        for (index, day) in MONTH_STARTS.iter().copied().enumerate() {
            assert_eq!(
                seasonal_factor_ppm(SeasonalSeries::Pollock, day),
                Ok(POLLOCK_PPM[index])
            );
            assert_eq!(
                seasonal_factor_ppm(SeasonalSeries::OtherSurimi, day),
                Ok(OTHER_SURIMI_PPM[index])
            );
            assert_eq!(
                seasonal_factor_ppm(SeasonalSeries::RedSeaBream, day),
                Ok(RED_SEA_BREAM_PPM[index])
            );
        }
    }

    #[test]
    fn raw_materials_use_the_author_assigned_series() {
        assert_eq!(series_for_raw_material("RM-001"), Some(SeasonalSeries::Pollock));
        for id in ["RM-002", "RM-003", "RM-004", "RM-005", "RM-006", "RM-007", "RM-008"] {
            assert_eq!(series_for_raw_material(id), Some(SeasonalSeries::OtherSurimi));
        }
        assert_eq!(series_for_raw_material("RM-017"), Some(SeasonalSeries::RedSeaBream));
        for id in ["RM-009", "RM-010", "RM-011", "RM-012", "RM-013", "RM-014", "RM-015", "RM-016"] {
            assert_eq!(raw_material_seasonal_factor_ppm(id, 1), Ok(None));
        }
    }

    #[test]
    fn interpolation_is_bounded_by_adjacent_anchors() {
        for series in [
            SeasonalSeries::Pollock,
            SeasonalSeries::OtherSurimi,
            SeasonalSeries::RedSeaBream,
        ] {
            for day in 1..=365 {
                let value = seasonal_factor_ppm(series, day).unwrap();
                assert!((300_000..=2_100_000).contains(&value));
            }
        }
    }

    #[test]
    fn year_boundary_uses_the_periodic_december_to_january_segment() {
        assert_eq!(
            seasonal_factor_ppm(SeasonalSeries::Pollock, 1),
            Ok(POLLOCK_PPM[0])
        );
        let dec31 = seasonal_factor_ppm(SeasonalSeries::Pollock, 365).unwrap();
        assert!((POLLOCK_PPM[11]..=POLLOCK_PPM[0]).contains(&dec31)
            || (POLLOCK_PPM[0]..=POLLOCK_PPM[11]).contains(&dec31));
    }

    #[test]
    fn capacity_scaling_preserves_fractional_capacity_and_rounds_units() {
        assert_eq!(
            seasonally_adjusted_capacity_milli("RM-001", 1, 100_000),
            Ok(Some(97_500))
        );
        assert_eq!(
            seasonally_adjusted_capacity("RM-001", 1, 100),
            Ok(Some(98))
        );
        assert_eq!(
            seasonally_adjusted_capacity("RM-009", 1, 100),
            Ok(None)
        );
    }

    #[test]
    fn future_capacity_uses_each_future_calendar_days_factor() {
        let raw = vec![100_000, 100_000, 100_000];
        let adjusted =
            seasonally_adjusted_expected_capacity_milli("RM-001", 1, &raw).unwrap();
        assert_eq!(adjusted[0], 97_500);
        let adjusted =
            seasonally_adjusted_expected_capacity_milli("RM-001", 32, &raw).unwrap();
        assert_eq!(adjusted, vec![95_600, 1_040_000 * 100 / 1_000, 1_074_000 * 100 / 1_000]);
    }

    #[test]
    fn invalid_day_is_rejected() {
        assert_eq!(
            seasonal_factor_ppm(SeasonalSeries::Pollock, 0),
            Err(SeasonalError::InvalidDay)
        );
        assert_eq!(
            seasonal_factor_ppm(SeasonalSeries::Pollock, 366),
            Err(SeasonalError::InvalidDay)
        );
    }
}
