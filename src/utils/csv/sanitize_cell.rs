//! Sanitizes and escapes individual CSV cells with formula-injection neutralization.

/// Strips NUL bytes, neutralizes spreadsheet formula injection (OWASP),
/// and applies RFC 4180 quoting when needed.
pub fn sanitize_csv_cell(value: &str) -> String {
    let cleaned: String = value.chars().filter(|&c| c != '\0').collect();

    let needs_formula_prefix = cleaned.starts_with(['=', '+', '-', '@', '\t', '\r'])
        || cleaned.trim_start().starts_with(['=', '+', '-', '@']);

    let neutralized = if needs_formula_prefix {
        format!("'{cleaned}")
    } else {
        cleaned
    };

    let needs_quotes = neutralized.contains([',', '"', '\n', '\r'])
        || neutralized.starts_with(' ')
        || neutralized.ends_with(' ');

    if needs_quotes {
        format!("\"{}\"", neutralized.replace('"', "\"\""))
    } else {
        neutralized
    }
}
