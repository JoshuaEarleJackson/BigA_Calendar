// Fixture: exactly cyclomatic complexity 7 (1 + 6 decision points). Must PASS.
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
    "huge"
}
