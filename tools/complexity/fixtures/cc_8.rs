// Fixture: exactly cyclomatic complexity 8 (1 + 7 decision points). Must FAIL.
// Only plain `if` branches are used so every McCabe-style counter agrees.
pub fn classify(n: i32) -> &'static str {
    if n < -100 {
        return "very negative";
    }
    if n < 0 {
        return "negative";
    }
    if n == 0 {
        return "zero";
    }
    if n < 10 {
        return "small";
    }
    if n < 100 {
        return "medium";
    }
    if n < 1000 {
        return "large";
    }
    if n < 10_000 {
        return "very large";
    }
    "huge"
}
