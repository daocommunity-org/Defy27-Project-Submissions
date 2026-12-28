//! Appends a sanitized RFC 4180 CSV row to an output buffer.

use crate::utils::csv::sanitize_csv_cell;

/// Sanitizes each cell in `fields`, joins with commas, and terminates with `\r\n`.
pub fn push_csv_row(out: &mut String, fields: &[&str]) {
    for (idx, field) in fields.iter().enumerate() {
        if idx > 0 {
            out.push(',');
        }
        out.push_str(&sanitize_csv_cell(field));
    }
    out.push_str("\r\n");
}
