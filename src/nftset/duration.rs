use std::time::Duration;

/// Parse the timeout syntax inherited from Go's time.ParseDuration into nanoseconds.
pub(super) fn parse(input: &str) -> Option<i64> {
    let negative = input.starts_with('-');
    let mut input = input.strip_prefix(['+', '-']).unwrap_or(input);
    if input == "0" {
        return Some(0);
    }
    if input.is_empty() {
        return None;
    }

    let mut nanos = 0u64;
    while !input.is_empty() {
        let (whole, rest) = split_digits(input);
        let (fraction, rest) = rest
            .strip_prefix('.')
            .map(split_digits)
            .unwrap_or(("", rest));
        if whole.is_empty() && fraction.is_empty() {
            return None;
        }
        let unit_len = rest
            .find(|ch: char| ch.is_ascii_digit() || ch == '.')
            .unwrap_or(rest.len());
        let (unit, remaining) = rest.split_at(unit_len);
        let unit = match unit {
            "ns" => Duration::from_nanos(1),
            "us" | "µs" | "μs" => Duration::from_micros(1),
            "ms" => Duration::from_millis(1),
            "s" => Duration::from_secs(1),
            "m" => Duration::from_secs(60),
            "h" => Duration::from_secs(3600),
            _ => return None,
        }
        .as_nanos() as u64;
        let whole = if whole.is_empty() {
            0
        } else {
            whole.parse::<u64>().ok()?
        };
        nanos = nanos.checked_add(whole.checked_mul(unit)?)?;
        nanos = nanos.checked_add(fraction_to_nanos(fraction, unit))?;
        input = remaining;
    }

    if negative {
        0i64.checked_sub_unsigned(nanos)
    } else {
        i64::try_from(nanos).ok()
    }
}

fn split_digits(input: &str) -> (&str, &str) {
    let rest = input.trim_start_matches(|ch: char| ch.is_ascii_digit());
    input.split_at(input.len() - rest.len())
}

fn fraction_to_nanos(fraction: &str, unit: u64) -> u64 {
    let mut value = 0u128;
    let mut scale = 1.0;
    for digit in fraction.bytes() {
        let next = value * 10 + u128::from(digit - b'0');
        if next > 1 << 63 {
            break;
        }
        value = next;
        scale *= 10.0;
    }
    // Match Go's rounding before truncating the result to whole nanoseconds.
    (value as f64 * (unit as f64 / scale)) as u64
}
