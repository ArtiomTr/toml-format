# TOML Formatting Specification v0

This document defines the formatting rules applied by `toml-format`.

## Design philosophy

- **Maximally opinionated, minimal configuration** — inspired by gofmt, Prettier, and Black.
- **Deterministic** — same input always produces same output.
- **Idempotent** — formatting already-formatted output is a no-op.
- No "preserve original formatting" escape hatches.

## Configuration

Only these options exist. Everything else is a fixed opinion.

| Option             | Type   | Default | Description                                                                 |
|--------------------|--------|---------|-----------------------------------------------------------------------------|
| `column_width`     | `u32`  | `80`    | Target maximum line width.                                                  |
| `indent_width`     | `u32`  | `4`     | Number of spaces per indentation level.                                     |
| `reorder_keys`     | `bool` | `true`  | Reorder sections and keys in `Cargo.toml` files. No-op for other files.     |
| `trailing_newline` | `bool` | `true`  | Ensure file ends with a newline.                                            |

Not configurable (and never will be):
- Indentation style — always spaces, never tabs.
- Line endings — always LF (`\n`).
- Key-value alignment — never.
- Quote style — TOML has no single-vs-double debate; preserved as authored.

---

## 1. Whitespace

### 1.1 Indentation
- Top-level key/value pairs are not indented.
- Indentation uses spaces only. Tabs are replaced with `indent_width` spaces.

### 1.2 Trailing whitespace
- All trailing whitespace on every line is removed.

### 1.3 Final newline
- When `trailing_newline` is `true`, the file ends with exactly one `\n`.
- When `false`, no trailing newline is added or removed.

### 1.4 Line endings
- All line endings are normalized to `\n` (LF). No configuration for CRLF.

---

## 2. Blank lines

- One blank line before each table header (`[table]`) or array-of-tables header (`[[array]]`), except at the start of the file.
- No blank line between a table header and its first key/value pair.
- Consecutive blank lines within a table body are collapsed to at most one.
- No leading blank lines at the start of the file.
- No trailing blank lines at the end of the file (only the final newline from §1.3).

---

## 3. Key/value pairs

### 3.1 Assignment spacing
- Exactly one space before and after `=`. No vertical alignment.
```toml
name = "toml-format"
version = "0.1.0"
```

### 3.2 Key format
- Bare keys are used when the key matches `[A-Za-z0-9_-]+`.
- Quoted keys are used only when the key contains characters outside that set.
- Dotted keys are preserved as authored (not expanded into nested tables, not collapsed).

---

## 4. Strings

- String types (basic `"`, literal `'`, multi-line `"""`, multi-line literal `'''`) are preserved as authored.
- No re-quoting or escape changes.

---

## 5. Numbers

- Integer representations (decimal, hex `0x`, octal `0o`, binary `0b`) are preserved.
- Float formatting is preserved.
- Underscores in numeric literals are preserved.

---

## 6. Arrays

### 6.1 Single-line arrays
- Compact style — no spaces inside brackets, one space after each comma:
```toml
values = [1, 2, 3]
```

### 6.2 Multi-line arrays
- Each element on its own line, indented by `indent_width` spaces.
- Trailing comma after the last element.
- Closing `]` on its own line, not indented.
```toml
values = [
    1,
    2,
    3,
]
```

### 6.3 Auto-expand / auto-collapse
- A single-line array that exceeds `column_width` is expanded to multi-line.
- A multi-line array whose elements all fit on one line (within `column_width`) is collapsed to single-line.

---

## 7. Inline tables

### 7.1 Single-line inline tables
- One space after `{`, before `}`, and after each comma:
```toml
point = { x = 1, y = 2 }
```

### 7.2 Inline table expansion
- An inline table that exceeds `column_width` is converted to a standard `[table]` section.
- The TOML spec discourages multi-line inline tables; we enforce this by expanding them.

---

## 8. Tables

### 8.1 Table headers
- No spaces inside brackets:
```toml
[package]
[[bin]]
```

### 8.2 Table ordering
- For non-`Cargo.toml` files: tables are kept in their original order.
- For `Cargo.toml` files when `reorder_keys` is `true`: see §10.

---

## 9. Comments

- Comments are preserved in their original position.
- A single space is enforced between `#` and the comment text.
- Empty comments (`#` with no text) are left as-is.
```toml
# This is a comment
key = "value" # inline comment
```

---

## 10. Date/time

- Date and time values are preserved as authored. No reformatting.

---

## 11. Cargo.toml key ordering

These rules apply **only** to files named `Cargo.toml`, and **only** when `reorder_keys` is `true`.

### 11.1 Section ordering

Sections are reordered into this canonical order (derived from the Cargo Book and popular Rust project conventions):

1. `cargo-features`
2. `[package]`
3. `[lib]`
4. `[[bin]]`
5. `[[example]]`
6. `[[test]]`
7. `[[bench]]`
8. `[features]`
9. `[dependencies]`
10. `[dev-dependencies]`
11. `[build-dependencies]`
12. `[target.*]`
13. `[lints]`
14. `[badges]`
15. `[patch.*]`
16. `[replace]`
17. `[profile.*]`
18. `[workspace]`, `[workspace.package]`, `[workspace.dependencies]`, `[workspace.lints]`, etc.

Sections not in this list are placed at the end, in their original order.

### 11.2 Key ordering within `[package]` and `[workspace.package]`

1. `name` (always first)
2. `version` (always second)
3. All other keys in alphabetical order
4. `description` (always last)

### 11.3 Key ordering within all other tables

- Keys are sorted alphabetically.
