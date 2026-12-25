//! The pure domain model of the budgeting application.
//!
//! This crate has no I/O and no async code: money, transactions, the category
//! tree and the classification state live here.
use std::fmt;
use std::iter::Sum;
use std::ops::Add;
use std::ops::Sub;
use std::str::FromStr;

/// A currency less amount of money, stored exactly in minor units (cents).
///
/// `Money` is a newtype over `i64`, so arithmetic is exact and there is no
/// floating-point rounding. Use [`Money::checked_add`] for amounts that come
/// from untrusted input.
/// # Examples
/// ```
/// use domain::Money;
///
/// let price = Money::from_cents(1234);
/// assert_eq!(price.cents(), 1234);
/// ```

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
pub struct Money(i64);

impl Money {
    /// Zero constant
    pub const ZERO: Money = Money(0);

    /// Construct Money from cents
    pub fn from_cents(cents: i64) -> Self {
        Money(cents)
    }

    /// Returns money in cents
    pub fn cents(self) -> i64 {
        self.0
    }

    /// Adds two amounts, returns Some if no overflow, None otherwise
    pub fn checked_add(self, other: Self) -> Option<Self> {
        self.cents()
            .checked_add(other.cents())
            .map(Self::from_cents)
    }

    /// Subtracts two amounts, returns Some if no overflow, None otherwise
    pub fn checked_sub(self, other: Self) -> Option<Self> {
        self.cents()
            .checked_sub(other.cents())
            .map(Self::from_cents)
    }
}

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let sign = if self.0 < 0 { "-" } else { "" };
        let whole = (self.0 / 100).abs();
        let part = (self.0 % 100).abs();
        write!(f, "{sign}{whole}.{part:02}")
    }
}

impl Add for Money {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        self.checked_add(other).expect("Money addition overflowed")
    }
}

impl Sub for Money {
    type Output = Self;
    fn sub(self, other: Self) -> Self {
        self.checked_sub(other)
            .expect("Money subtraction overflowed")
    }
}

impl Sum for Money {
    fn sum<I: std::iter::Iterator<Item = Money>>(iter: I) -> Self {
        iter.fold(Money::ZERO, |acc, m| acc + m)
    }
}

/// Errors while parsing an amount of money from an string
#[derive(Debug, PartialEq, Eq)]
pub enum ParseMoneyError {
    /// An empty amount
    Empty,
    /// Amount with invalid format
    InvalidFormat,
    /// More than 2 decimals
    TooManyDecimals,
    /// Amount does not fit i64
    OutOfRange,
}

impl fmt::Display for ParseMoneyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = match self {
            Self::Empty => "amount is empty",
            Self::InvalidFormat => "invalid amount format",
            Self::TooManyDecimals => "more than one decimal place",
            Self::OutOfRange => "amount out of range",
        };
        f.write_str(text)
    }
}

impl FromStr for Money {
    type Err = ParseMoneyError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s.is_empty() {
            return Err(ParseMoneyError::Empty);
        }
        let (negative, unsigned) = match s.strip_prefix('-') {
            Some(rest) => (true, rest),
            None => (false, s),
        };
        let (whole, fraction) = match unsigned.split_once('.') {
            Some((w, f)) => (w, Some(f)),
            None => (unsigned, None),
        };
        let all_digits = |t: &str| !t.is_empty() && t.bytes().all(|b| b.is_ascii_digit());
        if !all_digits(whole) || fraction.is_some_and(|f| !all_digits(f)) {
            return Err(ParseMoneyError::InvalidFormat);
        }
        let fraction = fraction.unwrap_or("");
        if fraction.len() > 2 {
            return Err(ParseMoneyError::TooManyDecimals);
        }

        let whole: i128 = whole.parse().map_err(|_| ParseMoneyError::OutOfRange)?;
        let fraction: i128 = format!("{fraction:0<2}")
            .parse()
            .map_err(|_| ParseMoneyError::InvalidFormat)?;

        let magnitude = whole
            .checked_mul(100)
            .and_then(|w| w.checked_add(fraction))
            .ok_or(ParseMoneyError::OutOfRange)?;
        let signed = if negative {
            magnitude.checked_neg().ok_or(ParseMoneyError::OutOfRange)?
        } else {
            magnitude
        };
        i64::try_from(signed)
            .map(Money::from_cents)
            .map_err(|_| ParseMoneyError::OutOfRange)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn money_from_cents() {
        let m = Money::from_cents(1234);
        assert_eq!(m.cents(), 1234);
    }

    #[test]
    fn money_values_compare() {
        assert_eq!(Money::from_cents(100), Money::from_cents(100));
        assert_ne!(Money::from_cents(100), Money::from_cents(200));
    }

    #[test]
    fn money_is_usable_after_assignment() {
        let a = Money::from_cents(100);
        let b = a;
        assert_eq!(a.cents(), 100);
        assert_eq!(b.cents(), 100);
    }

    #[test]
    fn money_displays_with_two_decimals() {
        assert_eq!(Money::from_cents(1234).to_string(), "12.34");
        assert_eq!(Money::from_cents(5).to_string(), "0.05");
    }

    #[test]
    fn money_displays_negative_amounts() {
        assert_eq!(Money::from_cents(-250).to_string(), "-2.50");
        assert_eq!(Money::from_cents(-5).to_string(), "-0.05");
    }

    #[test]
    fn money_displays_the_smallest_amount() {
        assert_eq!(
            Money::from_cents(i64::MIN).to_string(),
            "-92233720368547758.08"
        );
    }

    #[test]
    fn checked_add_returns_the_sum() {
        let total = Money::from_cents(100).checked_add(Money::from_cents(250));
        assert_eq!(total, Some(Money::from_cents(350)));
    }

    #[test]
    fn checked_add_returns_none_on_overflow() {
        let total = Money::from_cents(i64::MAX).checked_add(Money::from_cents(1));
        assert_eq!(total, None);
    }

    #[test]
    fn money_adds_with_plus() {
        assert_eq!(
            Money::from_cents(100) + Money::from_cents(250),
            Money::from_cents(350)
        );
    }

    #[test]
    #[should_panic(expected = "Money addition overflowed")]
    fn plus_must_not_overflow_silently() {
        let _ = Money::from_cents(i64::MAX) + Money::from_cents(1);
    }

    #[test]
    #[should_panic]
    fn release_profile_checks_overflow() {
        let x = std::hint::black_box(i64::MAX);
        let _ = x + 1;
    }

    #[test]
    fn money_is_ordered() {
        assert!(Money::from_cents(100) < Money::from_cents(250));
        let mut v = vec![
            Money::from_cents(300),
            Money::from_cents(-5),
            Money::from_cents(100),
        ];
        v.sort();
        assert_eq!(
            v,
            vec![
                Money::from_cents(-5),
                Money::from_cents(100),
                Money::from_cents(300)
            ]
        );
    }

    #[test]
    fn money_subtracts() {
        assert_eq!(
            Money::from_cents(300) - Money::from_cents(100),
            Money::from_cents(200)
        );
    }

    #[test]
    fn checked_sub_returns_none_on_overflow() {
        assert_eq!(
            Money::from_cents(i64::MIN).checked_sub(Money::from_cents(1)),
            None
        );
    }

    #[test]
    #[should_panic(expected = "Money subtraction overflowed")]
    fn minus_panics_on_overflow() {
        let _ = Money::from_cents(i64::MIN) - Money::from_cents(1);
    }

    #[test]
    fn money_has_a_zero() {
        assert_eq!(Money::ZERO.cents(), 0);
    }

    #[test]
    fn money_sums_from_an_iterator() {
        let v = vec![
            Money::from_cents(100),
            Money::from_cents(250),
            Money::from_cents(-50),
        ];
        let total: Money = v.iter().copied().sum();
        assert_eq!(total, Money::from_cents(300));
    }

    #[test]
    #[should_panic]
    fn sum_must_not_overflow_silently() {
        let v = [Money::from_cents(i64::MAX), Money::from_cents(1)];
        let _: Money = v.iter().copied().sum();
    }

    #[test]
    fn parses_canonical_amounts() {
        assert_eq!("12.34".parse::<Money>(), Ok(Money::from_cents(1234)));
        assert_eq!("7".parse::<Money>(), Ok(Money::from_cents(700)));
        assert_eq!("12.3".parse::<Money>(), Ok(Money::from_cents(1230)));
        assert_eq!("-0.05".parse::<Money>(), Ok(Money::from_cents(-5)));
        assert_eq!("-7".parse::<Money>(), Ok(Money::from_cents(-700)));
    }

    #[test]
    fn rejects_malformed_amounts() {
        assert_eq!("".parse::<Money>(), Err(ParseMoneyError::Empty));
        for bad in ["abc", "-", "1.2.3", "--1", ".5", "1.", "+1", "1,5"] {
            assert_eq!(
                bad.parse::<Money>(),
                Err(ParseMoneyError::InvalidFormat),
                "input: {bad}"
            );
        }
    }

    #[test]
    fn parse_errors_have_readable_messages() {
        assert_eq!(ParseMoneyError::Empty.to_string(), "amount is empty");
        assert_eq!(
            ParseMoneyError::InvalidFormat.to_string(),
            "invalid amount format"
        );
    }

    #[test]
    fn rejects_more_than_two_decimals() {
        assert_eq!(
            "1.234".parse::<Money>(),
            Err(ParseMoneyError::TooManyDecimals)
        );
    }

    #[test]
    fn rejects_out_of_range_amounts() {
        assert_eq!(
            "92233720368547758.08".parse::<Money>(),
            Err(ParseMoneyError::OutOfRange)
        );
        assert_eq!(
            "99999999999999999999999999999999999999999".parse::<Money>(),
            Err(ParseMoneyError::OutOfRange)
        );
    }

    #[test]
    fn parse_inverts_display() {
        for cents in [0, 5, -5, 1234, -250, i64::MAX, i64::MIN] {
            let m = Money::from_cents(cents);
            assert_eq!(m.to_string().parse::<Money>(), Ok(m));
        }
    }
}
