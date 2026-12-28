//! Sanitizes and escapes individual CSV cells with formula-injection neutralization.

const FORMULA_LEAD_CHARS: [char; 10] = ['=', '+', '-', '@', '|', '\t', '\r', '\n', '\x0B', '\x0C'];
const FORMULA_TRIMMED_CHARS: [char; 5] = ['=', '+', '-', '@', '|'];

fn is_leading_ignorable(c: char) -> bool {
    c.is_whitespace()
        || matches!(
            c,
            '\u{FEFF}' | '\u{200B}' | '\u{200C}' | '\u{200D}' | '\u{2060}'
        )
}

/// Strips NUL bytes, neutralizes spreadsheet formula injection (OWASP),
/// and applies RFC 4180 quoting when needed.
pub fn sanitize_csv_cell(value: &str) -> String {
    let cleaned: String = value.chars().filter(|&c| c != '\0').collect();

    let trimmed = cleaned.trim_start_matches(is_leading_ignorable);
    let needs_formula_prefix =
        cleaned.starts_with(FORMULA_LEAD_CHARS) || trimmed.starts_with(FORMULA_TRIMMED_CHARS);

    let neutralized = if needs_formula_prefix {
        format!("'{cleaned}")
    } else {
        cleaned
    };

    let needs_quotes = neutralized.contains([',', '"', '\n', '\r', '\t'])
        || neutralized.chars().next().is_some_and(char::is_whitespace)
        || neutralized.chars().last().is_some_and(char::is_whitespace);

    if needs_quotes {
        format!("\"{}\"", neutralized.replace('"', "\"\""))
    } else {
        neutralized
    }
}
