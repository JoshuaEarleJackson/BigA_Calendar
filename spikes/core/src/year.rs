//! Year grid model: 12 month rows x 31 columns. Day n of every month is in
//! column n - 1 (no weekday offset); cells after a month's last day are blank.

use crate::{COLS, ROWS};

/// Full month names (accessibility labels).
pub const MONTH_NAMES: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];
/// Month row labels.
pub const MONTH_ABBR: [&str; 12] = [
    "JAN", "FEB", "MAR", "APR", "MAY", "JUN", "JUL", "AUG", "SEP", "OCT", "NOV", "DEC",
];
/// Monday = 0.
pub const WEEKDAY_NAMES: [&str; 7] = [
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
    "Sunday",
];

/// One date of the year.
#[derive(Clone, Copy, Debug)]
pub struct Day {
    /// 0-based day of year.
    pub ordinal: u16,
    /// 0-based month.
    pub month: u8,
    /// 1-based day of month.
    pub dom: u8,
    /// Monday = 0.
    pub weekday: u8,
    /// Grid row (= month).
    pub row: usize,
    /// Grid column (= day of month - 1).
    pub col: usize,
}

impl Day {
    /// Saturday or Sunday (shaded per cell).
    #[must_use]
    pub fn is_weekend(&self) -> bool {
        self.weekday >= 5
    }

    /// Full weekday name, "Monday" ... "Sunday".
    #[must_use]
    pub fn weekday_name(&self) -> &'static str {
        WEEKDAY_NAMES[self.weekday as usize]
    }
}

/// The year: days plus a (row, col) -> day lookup.
pub struct Year {
    /// Calendar year.
    pub year: i32,
    /// All days in order.
    pub days: Vec<Day>,
    grid: Vec<Option<u16>>,
}

fn is_leap(y: i32) -> bool {
    (y % 4 == 0 && y % 100 != 0) || y % 400 == 0
}

fn days_in_month(y: i32, m: u8) -> u8 {
    const DAYS: [u8; 12] = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    if m == 1 && is_leap(y) {
        29
    } else {
        DAYS[m as usize]
    }
}

/// Days since 1970-01-01 (H. Hinnant's `days_from_civil`).
fn days_from_civil(y: i32, m: u32, d: u32) -> i64 {
    let y = i64::from(if m <= 2 { y - 1 } else { y });
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let m = i64::from(m);
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + i64::from(d) - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// Monday = 0. 1970-01-01 was a Thursday (3).
fn weekday(y: i32, m: u8, d: u8) -> u8 {
    ((days_from_civil(y, u32::from(m) + 1, u32::from(d)) + 3).rem_euclid(7)) as u8
}

impl Year {
    /// Build the grid for `year`.
    #[must_use]
    pub fn new(year: i32) -> Self {
        let mut days = Vec::with_capacity(366);
        let mut grid = vec![None; ROWS * COLS];
        for m in 0..12u8 {
            for dom in 1..=days_in_month(year, m) {
                let col = dom as usize - 1;
                let ordinal = days.len() as u16;
                grid[m as usize * COLS + col] = Some(ordinal);
                days.push(Day {
                    ordinal,
                    month: m,
                    dom,
                    weekday: weekday(year, m, dom),
                    row: m as usize,
                    col,
                });
            }
        }
        Self { year, days, grid }
    }

    /// Day at grid cell, `None` for blank cells outside the month.
    #[must_use]
    pub fn at(&self, row: usize, col: usize) -> Option<&Day> {
        let idx = (*self.grid.get(row * COLS + col)?)?;
        self.days.get(idx as usize)
    }

    /// Ordinal of (month 0-based, day of month).
    #[must_use]
    pub fn ordinal(&self, month: u8, dom: u8) -> u16 {
        self.days
            .iter()
            .find(|d| d.month == month && d.dom == dom)
            .map_or(0, |d| d.ordinal)
    }

    /// "Thursday 10 June 2027".
    #[must_use]
    pub fn date_label(&self, d: &Day) -> String {
        format!(
            "{} {} {} {}",
            d.weekday_name(),
            d.dom,
            MONTH_NAMES[d.month as usize],
            self.year
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn year_2027_layout() {
        let y = Year::new(2027);
        assert_eq!(y.days.len(), 365);
        // 1 Jan 2027 is a Friday, but every month starts in column 0.
        assert_eq!(y.days[0].weekday, 4);
        assert_eq!(y.days[0].col, 0);
        assert_eq!(y.days[0].weekday_name(), "Friday");
        assert_eq!(y.at(0, 30).map(|d| d.dom), Some(31));
        let jun10 = y.days[y.ordinal(5, 10) as usize];
        assert_eq!(jun10.col, 9);
        assert_eq!(y.date_label(&jun10), "Thursday 10 June 2027");
        assert!(y.days.iter().all(|d| d.col == d.dom as usize - 1));
        // The longest month fills exactly COLS = 31 columns.
        assert_eq!(COLS, 31);
        assert_eq!(y.days.iter().map(|d| d.col).max(), Some(COLS - 1));
        // Feb 2027 has 28 days: columns 28..30 are blank; so is 31 April.
        assert!(y.at(1, 27).is_some());
        assert!((28..COLS).all(|c| y.at(1, c).is_none()));
        assert!(y.at(3, 30).is_none());
    }

    #[test]
    fn weekend_is_per_day() {
        let y = Year::new(2027);
        // 2 Jan 2027 is a Saturday, 3 Jan a Sunday, 4 Jan a Monday.
        let weekend: Vec<bool> = (0..3)
            .map(|c| y.at(0, c + 1).unwrap().is_weekend())
            .collect();
        assert_eq!(weekend, [true, true, false]);
        // Same column, different weekday: 2 Feb 2027 is a Tuesday.
        assert!(!y.at(1, 1).unwrap().is_weekend());
    }

    #[test]
    fn leap_year() {
        assert_eq!(Year::new(2028).days.len(), 366);
    }
}
