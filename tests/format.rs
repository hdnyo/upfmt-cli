use upfmt::{format_uptime, parse_seconds, split_uptime, ParseError};

#[test]
fn formats_days_hours_minutes() {
    assert_eq!(format_uptime(93_784), "1d 2h 3m");
}

#[test]
fn omits_zero_units() {
    assert_eq!(format_uptime(86_400), "1d");
    assert_eq!(format_uptime(3_600), "1h");
    assert_eq!(format_uptime(60), "1m");
}

#[test]
fn ignores_leftover_seconds() {
    assert_eq!(format_uptime(59), "0m");
    assert_eq!(format_uptime(93_844), "1d 2h 4m");
}

#[test]
fn splits_expected_parts() {
    let parts = split_uptime(90_061);
    assert_eq!(parts.days, 1);
    assert_eq!(parts.hours, 1);
    assert_eq!(parts.minutes, 1);
}

#[test]
fn parses_valid_values() {
    assert_eq!(parse_seconds("0"), Ok(0));
    assert_eq!(parse_seconds(" 93784 "), Ok(93_784));
}

#[test]
fn rejects_invalid_values() {
    assert_eq!(parse_seconds(""), Err(ParseError::Empty));
    assert_eq!(parse_seconds("   "), Err(ParseError::Empty));
    assert_eq!(parse_seconds("-3"), Err(ParseError::Negative));
    assert_eq!(parse_seconds("12x"), Err(ParseError::Invalid));
}
