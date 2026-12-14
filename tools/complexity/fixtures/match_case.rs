// Fixture: `match` arms.
// `weekday_name`: one match with 8 arms. McCabe counts each additional arm as
// a decision point: 1 + 7 = 8 (some tools count every arm: 1 + 8 = 9).
// Either way > 7, so it must FAIL.
// `is_weekend`: one match with 3 arms (one using `|`) -> at most 4. Must PASS.
pub fn weekday_name(d: u8) -> &'static str {
    match d {
        0 => "Mon",
        1 => "Tue",
        2 => "Wed",
        3 => "Thu",
        4 => "Fri",
        5 => "Sat",
        6 => "Sun",
        _ => "?",
    }
}

pub fn is_weekend(d: u8) -> Option<bool> {
    match d {
        5 | 6 => Some(true),
        0..=4 => Some(false),
        _ => None,
    }
}
