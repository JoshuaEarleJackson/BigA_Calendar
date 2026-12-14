// Fixture: the `?` operator is an early-return branch.
// `parse_all`: 7 `?` and no other branches. Each `?` counts as a decision
// point: 1 + 7 = 8, so it must FAIL (asserted by tools/complexity/test.sh).
pub fn parse_all(s: &[&str]) -> Result<i64, core::num::ParseIntError> {
    let a: i64 = s[0].parse()?;
    let b: i64 = s[1].parse()?;
    let c: i64 = s[2].parse()?;
    let d: i64 = s[3].parse()?;
    let e: i64 = s[4].parse()?;
    let f: i64 = s[5].parse()?;
    let g: i64 = s[6].parse()?;
    Ok(a + b + c + d + e + f + g)
}
