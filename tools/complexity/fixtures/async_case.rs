// Fixture: async fn and async block.
// `load`: async fn with 7 `if`s -> 8. Must FAIL (async does not exempt).
// `spawn_like`: 1 + 2 `if`s inside an async block = 3. Must PASS.
pub async fn load(n: i32) -> i32 {
    if n == 1 {
        return 1;
    }
    if n == 2 {
        return 2;
    }
    if n == 3 {
        return 3;
    }
    if n == 4 {
        return 4;
    }
    if n == 5 {
        return 5;
    }
    if n == 6 {
        return 6;
    }
    if n == 7 {
        return 7;
    }
    0
}

pub fn spawn_like(n: i32) -> impl core::future::Future<Output = i32> {
    async move {
        if n > 0 {
            return 1;
        }
        if n < 0 {
            return -1;
        }
        0
    }
}
