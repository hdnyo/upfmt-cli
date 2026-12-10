//! Formatting helpers for converting uptime seconds into days, hours, and minutes.
//!
//! The conversion is intentionally small: the command-line wrapper handles
//! argument parsing and input, while this module owns the arithmetic and
//! display rules.

use std::fmt;

/// The day/hour/minute pieces of an uptime value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UptimeParts {
    /// Whole days in the value.
    pub days: u64,
    /// Hours left after removing whole days.
    pub hours: u8,
    /// Minutes left after removing whole hours.
    pub minutes: u8,
}

/// Errors returned when parsing a seconds value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParseError {
    /// The input was empty or only whitespace.
    Empty,
    /// The input started with a minus sign.
    Negative,
    /// The input was not a whole number that fits in `u64`.
    Invalid,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self {
            ParseError::Empty => "value is empty",
            ParseError::Negative => "value must not be negative",
            ParseError::Invalid => "value must be a whole number of seconds",
        };
        f.write_str(message)
    }
}

impl std::error::Error for ParseError {}

/// Parse a decimal seconds value, allowing surrounding whitespace.
pub fn parse_seconds(input: &str) -> Result<u64, ParseError> {
    let value = input.trim();
    if value.is_empty() {
        return Err(ParseError::Empty);
    }
    if value.starts_with('-') {
        return Err(ParseError::Negative);
    }
    value.parse::<u64>().map_err(|_| ParseError::Invalid)
}

/// Split total seconds into whole days, hours, and minutes.
///
/// Seconds smaller than a minute are deliberately discarded.
pub fn split_uptime(total_seconds: u64) -> UptimeParts {
    let days = total_seconds / 86_400;
    let remainder = total_seconds % 86_400;
    let hours = (remainder / 3_600) as u8;
    let minutes = ((remainder % 3_600) / 60) as u8;
    UptimeParts { days, hours, minutes }
}

/// Format total seconds as a compact value such as `1d 2h 3m`.
///
/// Zero units are omitted. A value below one minute becomes `0m`.
pub fn format_uptime(total_seconds: u64) -> String {
    let parts = split_uptime(total_seconds);
    let mut pieces = Vec::new();
    if parts.days > 0 {
        pieces.push(format!("{}d", parts.days));
    }
    if parts.hours > 0 {
        pieces.push(format!("{}h", parts.hours));
    }
    if parts.minutes > 0 {
        pieces.push(format!("{}m", parts.minutes));
    }
    if pieces.is_empty() {
        pieces.push(String::from("0m"));
    }
    pieces.join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_trimmed_value() {
        assert_eq!(parse_seconds(" 42 "), Ok(42));
    }

    #[test]
    fn formats_zero_as_minutes() {
        assert_eq!(format_uptime(0), "0m");
    }

    #[test]
    fn splits_boundary_values() {
        let parts = split_uptime(90_061);
        assert_eq!(parts.days, 1);
        assert_eq!(parts.hours, 1);
        assert_eq!(parts.minutes, 1);
    }
}
