use crate::float::Digits;
use crate::number::Fraction;

/// The borders of Desmos: numbers below 10^-6 and above 10^9 use a power of ten.
const SMALLEST: i64 = -6;
const LARGEST: i64 = 9;

fn moderate(value: &Digits, whole: Option<&Fraction>) -> bool {
    let edge = value.first == LARGEST
        && value.digits == "1"
        && whole.is_none_or(|whole| {
            whole
                .top()
                .to_string()
                .trim_start_matches('-')
                .trim_end_matches('0')
                == "1"
        });
    value.first >= SMALLEST && (value.first < LARGEST || edge)
}

/// How many digits a row shows: six, but never fewer than stand before the point.
pub fn wanted(value: &Digits) -> u32 {
    if value.first < LARGEST {
        6.max(value.first + 1) as u32
    } else {
        6
    }
}

fn placed(value: &Digits) -> String {
    let count = value.digits.len() as i64;
    if value.first < 0 {
        format!(
            "0.{}{}",
            "0".repeat((-value.first - 1) as usize),
            value.digits
        )
    } else if count > value.first + 1 {
        let (whole, part) = value.digits.split_at(value.first as usize + 1);
        format!("{whole}.{part}")
    } else {
        format!(
            "{}{}",
            value.digits,
            "0".repeat((value.first + 1 - count) as usize)
        )
    }
}

/// A number as the row shows it, with a real minus sign.
pub fn shown(value: &Digits, whole: Option<&Fraction>) -> String {
    let minus = if value.negative { "−" } else { "" };
    if let Some(whole) = whole
        && moderate(value, Some(whole))
    {
        return format!("{minus}{}", whole.abs());
    }
    if value.digits == "0" {
        return "0".into();
    }
    if moderate(value, whole) {
        return format!("{minus}{}", placed(value));
    }
    let (first, rest) = value.digits.split_at(1);
    let point = if rest.is_empty() { "" } else { "." };
    format!(
        "{minus}{first}{point}{rest} × 10^{}",
        value.first.to_string().replace('-', "−")
    )
}

/// A number as other programs understand it.
pub fn plain(value: &Digits, whole: Option<&Fraction>) -> String {
    let minus = if value.negative { "-" } else { "" };
    if let Some(whole) = whole
        && value.first < 15
    {
        return whole.to_string();
    }
    if value.digits == "0" {
        return "0".into();
    }
    if (-7..15).contains(&value.first) {
        return format!("{minus}{}", placed(value));
    }
    let (first, rest) = value.digits.split_at(1);
    let point = if rest.is_empty() { "" } else { "." };
    format!("{minus}{first}{point}{rest}e{}", value.first)
}

#[cfg(test)]
mod tests {
    use crate::number::Fraction;
    use crate::sheet::show;
    use crate::stop::Stop;
    use crate::tree::{number, over, whole};
    use std::time::Duration;

    fn look(top: i64, bottom: i64) -> (String, String) {
        let stop = Stop::after(Duration::from_secs(5));
        let value = show(&number(Fraction::of(top, bottom)), false, &stop).unwrap();
        (value.text, value.copy)
    }

    #[test]
    fn answers_have_six_digits_mr31() {
        assert_eq!(look(1, 3).0, "0.333333");
        assert_eq!(look(2, 4).0, "0.5");
        assert_eq!(look(1_000_000, 3).0, "333333");
        assert_eq!(look(493_827_157, 4).0, "123456789");
        assert_eq!(
            look(-1, 3),
            ("−0.333333".into(), "-0.333333333333333".into())
        );
    }

    #[test]
    fn powers_of_ten_begin_where_desmos_begins_mr32() {
        for (top, bottom, wanted) in [
            (1_000_000_000, 1, "1000000000"),
            (1_000_000_001, 1, "1 × 10^9"),
            (1_234_567_890, 1, "1.23457 × 10^9"),
            (999_999_999, 1, "999999999"),
            (-1_000_000_000, 1, "−1000000000"),
            (10_000_000_000, 1, "1 × 10^10"),
            (10_000_000_000, 3, "3.33333 × 10^9"),
            (1, 1_000_000, "0.000001"),
            (9, 10_000_000, "9 × 10^−7"),
            (1, 3_000_000, "3.33333 × 10^−7"),
            (1, 300_000, "0.00000333333"),
            (1, -30_000_000, "−3.33333 × 10^−8"),
        ] {
            assert_eq!(look(top, bottom).0, wanted, "{top}/{bottom}");
        }
    }

    #[test]
    fn too_large_begins_beyond_ten_thousand_digits_mr33() {
        let stop = Stop::after(Duration::from_secs(5));
        let ten = |n: i64| crate::tree::to_the(&whole(10), n);
        assert_eq!(
            show(&ten(10_000), false, &stop).unwrap().text,
            "1 × 10^10000"
        );
        assert!(show(&ten(10_001), false, &stop).is_err());
        assert_eq!(
            show(&over(&whole(1), &ten(20_000)), false, &stop)
                .unwrap()
                .text,
            "1 × 10^−20000"
        );
    }
}
