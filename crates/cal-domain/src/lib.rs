//! Calendar domain model for BigA Calendar.
//!
//! This crate is UI-independent. It is a placeholder in milestone M0 so the
//! workspace has something for CI to format, lint, test and build.

/// Number of weekday-aligned columns in one month row of the year grid.
///
/// Each month row starts on a Monday column. A month whose first day is a
/// Sunday is offset by 6 columns, and the longest month has 31 days, so
/// `6 + 31 = 37` columns are always enough (see `docs/decisions.md`).
#[must_use]
pub const fn year_grid_columns() -> u8 {
    6 + 31
}

#[cfg(test)]
mod tests {
    use super::year_grid_columns;

    #[test]
    fn year_grid_has_37_columns() {
        assert_eq!(year_grid_columns(), 37);
    }
}
