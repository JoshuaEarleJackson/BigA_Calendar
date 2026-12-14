// Fixture: closure inside a function.
// Outer body: 3 `if`s + 1 `for`. Closure body: 3 `if`s.
// Counted together (closure is part of the function as written): 1 + 4 + 3 = 8.
// Counted separately: outer 5, closure 4.
// Policy (docs/complexity.md): closures count toward the enclosing function,
// so this fixture must FAIL.
pub fn bucket_all(values: &[i32]) -> Vec<u8> {
    let bucket = |v: i32| {
        if v < 0 {
            return 0;
        }
        if v < 10 {
            return 1;
        }
        if v < 100 {
            return 2;
        }
        3
    };
    let mut out = Vec::new();
    if values.is_empty() {
        return out;
    }
    if values.len() > 1000 {
        return out;
    }
    for v in values {
        if *v == i32::MIN {
            continue;
        }
        out.push(bucket(*v));
    }
    out
}
