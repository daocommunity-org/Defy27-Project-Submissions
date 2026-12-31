# CSV Utilities (`src/utils/csv/`)

Formula-injection-safe RFC 4180 CSV helpers reused across admin and sponsor export services.

| File | Function | Description |
| :--- | :--- | :--- |
| [`sanitize_cell.rs`](./sanitize_cell.rs) | `sanitize_csv_cell` | Strips NUL bytes, prefixes formula-leading characters with `'`, and applies RFC 4180 quoting. |
| [`write_row.rs`](./write_row.rs) | `push_csv_row` | Appends a comma-joined sanitized row terminated with `\r\n`. |
