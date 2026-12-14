//! Calendar domain model for BigA Calendar.
//!
//! This crate is UI-independent. It is a placeholder in milestone M0 so the
//! workspace has something for CI to format, lint, test and build.

/// Number of day columns in one month row of the year grid.
///
/// Every month starts in column 0 (day `n` is in column `n - 1`, with no
/// weekday offset) and the longest month has 31 days, so 31 columns are
/// always enough (see decision D1 in `docs/decisions.md`).
#[must_use]
pub const fn year_grid_columns() -> u8 {
    31
}

#[cfg(test)]
mod tests {
    use super::year_grid_columns;

    #[test]
    fn year_grid_has_31_columns() {
        assert_eq!(year_grid_columns(), 31);
    }
}
