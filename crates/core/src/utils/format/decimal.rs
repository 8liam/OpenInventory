//! Decimal digits of a double, and the half-expand rounding JavaScript applies to them.

use std::fmt::Write as _;

/// Enough digits to see which side of a half any double falls on.
const EXACT_DIGITS: usize = 40;
const HALF: u8 = 5;

/// A non-negative decimal: `0.d1d2d3… × 10^point`, without leading zeros. No digits means zero.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Decimal {
    digits: Vec<u8>,
    point: i32,
}

impl Decimal {
    /// The shortest decimal that parses back to `value`. Intl rounds this one, which is why 1.005
    /// becomes 1.01 although the double sits just below the half. The sign is dropped.
    pub(crate) fn shortest(value: f64) -> Self {
        Self::from_scientific(&format!("{:e}", value.abs()))
    }

    /// The value the double really holds, which `toFixed` and `toPrecision` round.
    pub(crate) fn exact(value: f64) -> Self {
        Self::from_scientific(&format!("{:.*e}", EXACT_DIGITS, value.abs()))
    }

    fn from_scientific(text: &str) -> Self {
        let (mantissa, exponent) = text.split_once('e').unwrap_or((text, "0"));
        let digits = mantissa
            .bytes()
            .filter(u8::is_ascii_digit)
            .map(|byte| byte - b'0')
            .collect();
        let exponent: i32 = exponent.parse().unwrap_or(0);
        Self {
            digits,
            point: exponent + 1,
        }
        .trimmed()
    }

    fn trimmed(mut self) -> Self {
        while self.digits.last() == Some(&0) {
            self.digits.pop();
        }
        if self.digits.is_empty() || self.digits[0] == 0 {
            return Self {
                digits: Vec::new(),
                point: 0,
            };
        }
        self
    }

    pub(crate) fn is_zero(&self) -> bool {
        self.digits.is_empty()
    }

    /// Power of ten of the first digit: 3 for 1234.
    pub(crate) fn exponent(&self) -> i32 {
        self.point - 1
    }

    pub(crate) fn scaled(mut self, power_of_ten: i32) -> Self {
        if !self.is_zero() {
            self.point += power_of_ten;
        }
        self
    }

    /// Rounds half away from zero to `count` digits after the point.
    pub(crate) fn round_fraction(self, count: usize) -> Self {
        let keep = self
            .point
            .saturating_add(i32::try_from(count).unwrap_or(i32::MAX));
        self.round_digits(keep)
    }

    /// Rounds half away from zero to `count` significant digits.
    pub(crate) fn round_significant(self, count: usize) -> Self {
        self.round_digits(i32::try_from(count).unwrap_or(i32::MAX))
    }

    fn round_digits(mut self, keep: i32) -> Self {
        let Ok(keep) = usize::try_from(keep) else {
            return Self {
                digits: Vec::new(),
                point: 0,
            };
        };
        if keep >= self.digits.len() {
            return self;
        }
        let round_up = self.digits[keep] >= HALF;
        self.digits.truncate(keep);
        if round_up {
            self.add_one_to_last();
        }
        self.trimmed()
    }

    fn add_one_to_last(&mut self) {
        for digit in self.digits.iter_mut().rev() {
            if *digit < 9 {
                *digit += 1;
                return;
            }
            *digit = 0;
        }
        self.digits.insert(0, 1);
        self.point += 1;
    }

    /// The digit worth `10^power`.
    fn digit(&self, power: i32) -> char {
        let index = usize::try_from(self.exponent() - power).ok();
        let digit = index
            .and_then(|index| self.digits.get(index))
            .copied()
            .unwrap_or(0);
        char::from(b'0' + digit)
    }

    pub(crate) fn whole(&self) -> String {
        (0..=self.exponent().max(0))
            .rev()
            .map(|power| self.digit(power))
            .collect()
    }

    /// Digits after the point, padded with zeros to `min`.
    pub(crate) fn fraction(&self, min: usize) -> String {
        let used = i32::try_from(self.digits.len()).unwrap_or(i32::MAX) - self.point;
        let count = used.max(i32::try_from(min).unwrap_or(i32::MAX));
        (1..=count).map(|place| self.digit(-place)).collect()
    }

    pub(crate) fn to_f64(&self) -> f64 {
        let mut text = String::from("0.");
        text.extend(self.digits.iter().map(|digit| char::from(b'0' + digit)));
        // Writing to a String cannot fail.
        let _ = write!(text, "e{}", self.point);
        text.parse().unwrap_or(f64::NAN)
    }
}

/// `Number(value.toFixed(digits))`.
pub(crate) fn round_to_fixed(value: f64, digits: usize) -> f64 {
    if !value.is_finite() {
        return value;
    }
    Decimal::exact(value)
        .round_fraction(digits)
        .to_f64()
        .copysign(value)
}
