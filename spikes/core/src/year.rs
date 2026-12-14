//! Year grid model: 12 month rows x 37 Monday-aligned columns.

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
    /// Grid column.
    pub col: usize,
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
            let offset = weekday(year, m, 1) as usize;
            for dom in 1..=days_in_month(year, m) {
                let col = offset + dom as usize - 1;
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
            WEEKDAY_NAMES[d.weekday as usize], d.dom, MONTH_NAMES[d.month as usize], self.year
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
        // 1 Jan 2027 is a Friday -> column 4.
        assert_eq!(y.days[0].weekday, 4);
        assert_eq!(y.days[0].col, 4);
        let jun10 = y.days[y.ordinal(5, 10) as usize];
        assert_eq!(y.date_label(&jun10), "Thursday 10 June 2027");
        assert!(y.days.iter().all(|d| d.col < COLS));
        assert!(y.at(0, 0).is_none());
    }

    #[test]
    fn leap_year() {
        assert_eq!(Year::new(2028).days.len(), 366);
    }
}
