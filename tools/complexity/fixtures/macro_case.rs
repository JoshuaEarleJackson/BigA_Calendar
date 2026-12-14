// Fixture: branches written inside macro invocations.
// `checked`: 1 + 7 `&&`/`||` operators written inside `assert!` = 8 if macro
// arguments are counted as written. Must FAIL under the documented policy.
// Code produced by macro *expansion* is never seen (tools parse source only).
pub fn checked(a: bool, b: bool, c: bool, d: bool) {
    assert!(a || b || c || d);
    assert!(a && b && c && d);
    assert!(a || b);
}
