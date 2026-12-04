//! Exact integer arithmetic used by the bounded economic transition.

use core::fmt;

const RATE_SCALE: u128 = 1_000_000_000;
const GAME_DAYS: u128 = 220;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ArithmeticError {
    DivisionByZero,
    Overflow,
}

impl fmt::Display for ArithmeticError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DivisionByZero => formatter.write_str("division by zero"),
            Self::Overflow => formatter.write_str("exact arithmetic overflow"),
        }
    }
}

impl std::error::Error for ArithmeticError {}

/// Rounds a non-negative rational to the nearest integer, ties to even.
pub fn round_half_even(numerator: u128, denominator: u128) -> Result<u128, ArithmeticError> {
    if denominator == 0 {
        return Err(ArithmeticError::DivisionByZero);
    }
    let quotient = numerator / denominator;
    let remainder = numerator % denominator;
    let doubled = remainder.checked_mul(2).ok_or(ArithmeticError::Overflow)?;
    if doubled > denominator || (doubled == denominator && quotient % 2 == 1) {
        quotient.checked_add(1).ok_or(ArithmeticError::Overflow)
    } else {
        Ok(quotient)
    }
}

/// Returns the positive daily debit for a negative opening cash balance.
pub fn daily_loan_interest(
    opening_cash: i64,
    annual_rate_ppb: u32,
) -> Result<i64, ArithmeticError> {
    if opening_cash >= 0 {
        return Ok(0);
    }
    let magnitude =
        u128::try_from(-i128::from(opening_cash)).map_err(|_| ArithmeticError::Overflow)?;
    let numerator = magnitude
        .checked_mul(u128::from(annual_rate_ppb))
        .ok_or(ArithmeticError::Overflow)?;
    let amount = round_half_even(numerator, RATE_SCALE * GAME_DAYS)?;
    i64::try_from(amount).map_err(|_| ArithmeticError::Overflow)
}

/// Applies a non-negative rate to a non-negative amount using profile rounding.
pub fn mul_rate(amount: u128, rate_ppb: u32) -> Result<u128, ArithmeticError> {
    round_half_even(
        amount
            .checked_mul(u128::from(rate_ppb))
            .ok_or(ArithmeticError::Overflow)?,
        RATE_SCALE,
    )
}

/// Equation (3) transition using the runtime's uniform raw-u64 draw and truncation policy.
pub fn supplier_capacity(prior: u32, raw: u64) -> Result<u32, ArithmeticError> {
    let two64 = i128::from(u64::MAX) + 1;
    let denominator = 200_i128
        .checked_mul(two64)
        .ok_or(ArithmeticError::Overflow)?;
    let numerator = i128::from(prior)
        .checked_mul(denominator)
        .and_then(|value| value.checked_add(11_000_i128 * i128::from(raw)))
        .and_then(|value| value.checked_sub(5_500_i128 * two64))
        .and_then(|value| value.checked_add((550_i128 - i128::from(prior)) * 2 * two64))
        .ok_or(ArithmeticError::Overflow)?;
    u32::try_from((numerator / denominator).max(1)).map_err(|_| ArithmeticError::Overflow)
}

/// Customer trend transition using nano-unit Q and ppb trend.
pub fn customer_trend(
    q_nano: u64,
    trend_ppb: u64,
    epsilon_ppb: i64,
    q_min_nano: u64,
    q_max_nano: u64,
) -> Result<(u64, u64), ArithmeticError> {
    let next_trend =
        (i128::from(trend_ppb) + i128::from(epsilon_ppb)).clamp(950_000_000, 1_052_631_579);
    let next_q = round_half_even(
        u128::from(q_nano)
            .checked_mul(u128::from(trend_ppb))
            .ok_or(ArithmeticError::Overflow)?,
        RATE_SCALE,
    )?;
    let next_q = u64::try_from(next_q).map_err(|_| ArithmeticError::Overflow)?;
    if next_q < q_min_nano {
        Ok((q_min_nano, 1_000_000_000))
    } else if next_q > q_max_nano {
        Ok((q_max_nano, 1_000_000_000))
    } else {
        Ok((
            next_q,
            u64::try_from(next_trend).map_err(|_| ArithmeticError::Overflow)?,
        ))
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AllocationRequest {
    pub id: String,
    pub quantity: u32,
    pub reputation_ppm: u32,
    pub due_day: u32,
}

#[cfg(test)]
mod tests {
    use super::{customer_trend, daily_loan_interest, round_half_even, supplier_capacity};

    #[test]
    fn ties_round_to_even() {
        assert_eq!(round_half_even(5, 2), Ok(2));
        assert_eq!(round_half_even(7, 2), Ok(4));
        assert_eq!(round_half_even(1, 2), Ok(0));
        assert_eq!(round_half_even(3, 2), Ok(2));
    }

    #[test]
    fn matches_contract_interest_vector() {
        assert_eq!(
            daily_loan_interest(-1_000_000_000, 100_000_000),
            Ok(454_545)
        );
        assert_eq!(daily_loan_interest(0, 100_000_000), Ok(0));
        assert_eq!(daily_loan_interest(1_000_000_000, 100_000_000), Ok(0));
    }

    #[test]
    fn tac_scm_08_capacity_and_customer_trend_vectors() {
        assert_eq!(supplier_capacity(550, 0), Ok(522));
        assert_eq!(supplier_capacity(700, 1_u64 << 63), Ok(698));
        assert_eq!(
            customer_trend(
                25_000_000_000,
                950_000_000,
                -10_000_000,
                25_000_000_000,
                100_000_000_000,
            ),
            Ok((25_000_000_000, 1_000_000_000))
        );
        assert_eq!(
            customer_trend(
                100_000_000_000,
                1_000_000_000,
                10_000_000,
                25_000_000_000,
                100_000_000_000,
            ),
            Ok((100_000_000_000, 1_010_000_000))
        );
        assert_eq!(
            customer_trend(
                50_000_000_000,
                1_010_000_000,
                10_000_000,
                25_000_000_000,
                100_000_000_000,
            ),
            Ok((50_500_000_000, 1_020_000_000))
        );
        assert_eq!(
            customer_trend(
                25_000_000_000,
                1_000_000_000,
                -10_000_000,
                25_000_000_000,
                100_000_000_000,
            ),
            Ok((25_000_000_000, 990_000_000))
        );
    }
}
