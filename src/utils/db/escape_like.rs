//! Escapes PostgreSQL `LIKE` / `ILIKE` wildcard characters (`\`, `%`, `_`).

/// Escapes `\`, `%`, and `_` in user-supplied substring search terms for safe `ILIKE ... ESCAPE '\'`.
pub fn escape_like_pattern(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        if matches!(ch, '\\' | '%' | '_') {
            out.push('\\');
        }
        out.push(ch);
    }
    out
}
