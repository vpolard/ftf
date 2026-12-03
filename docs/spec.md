## File encoding and lexical rules

- **Character encoding:** Files must be valid **UTF-8**.
- **Whitespace:** ASCII space (`0x20`) and horizontal tab (`0x09`) are recognized as inline whitespace.
- **Line endings & newlines:** Linefeeds (`\n`, `0x0A`) and carriage-return linefeeds (`\r\n`) are treated as whitespace outside of single-line strings and comments, allowing multi-line formatting inside arrays and tuples.
- **Statement termination:** Every key-value assignment must be terminated with a semicolon (`;`).
- **Comments:** Comments begin with `#` and extend to the end of the line. Both full-line and inline comments are valid.

```
# Full-line comment
port: u16 = 8080; # Inline comment
```

## Structure and sections

A configuration file consists of semicolon-terminated key-value pairs optionally grouped under `[section]` headers.
- **Section headers:** Enclosed in square brackets (`[section_name]`). Section headers do not use a trailing semicolon and follow the same character rules as keys, in addition to support `.` to narrow a section (`[section.subsection]`).
- **Scope:** Keys declared before any section header belong to the root scope. Keys declared after a `[section]` header belong to that section until the next section header appears.

```
app_name: str = "worker";

[server]
host: str = "127.0.0.1";
port: u16 = 8080;
```

## Keys & type annotations

Every key-value assignment requires an explicit type annotation (`key: type = value;`).
- **Key charset:** Key names may only contain ASCII alphanumeric characters (`a-z`, `A-Z`, `0-9`), hyphens (`-`), and underscores (`_`).
- **Mandatory typing:** Omitting `: type` or the trailing `;` is forbidden and should produce a parsing error.

```
max-retries: u8 = 3;
enable_logs: bool = true;
```

## Primitive value types

### String (`str`)

UTF-8 text enclosed in either double quotes (`"..."`) or single quotes (`'...'`).
- **Double-quoted strings (`"..."`):** Standard UTF-8 strings *(escape sequence rules to be defined)*.
- **Single-quoted strings (`'...'`):** Literal UTF-8 strings representing exact byte content without escape interpretation *(quote-inclusion rules to be defined)*.

```
greeting: str = "Hello, world!";
raw_path: str = 'C:\Users\admin\config';
```

### Integers (`i8`–`i128`, `u8`–`u128`)

Whole numbers bounded by their explicit bit width and signedness.
- **Signed types:** `i8`, `i16`, `i32`, `i64`, `i128`
- **Unsigned types:** `u8`, `u16`, `u32`, `u64`, `u128`
- **Number formatting:**
  - Underscores (`_`) are permitted as visual separators between digits (e.g., `1_000_000`).
  - Radix prefixes are supported for binary (`0b`), octal (`0o`), and hexadecimal (`0x`) literals.

```
offset: i32 = -42;
count: u64 = 1_000_000;
mask: u8 = 0b1111_0000;
perms: u16 = 0o755;
color: u32 = 0xFF_00_AA;
```

### Floats (`f32`, `f64`)

IEEE-754 floating-point numbers in 32-bit (`f32`) or 64-bit (`f64`) precision.
- **Number formatting:** Supports standard decimal notation and scientific notation (`e` / `E`). Special values (`inf`, `nan`) are not supported.

```
ratio: f32 = 0.42;
avogadro: f64 = 6.022e23;
epsilon: f64 = 1.5E-9;
```

### `bool` (Boolean)

Logical boolean values represented strictly as `true` or `false`.

```
debug: bool = false;
```

## Collection types

Collections must contain at least one element (empty collections are invalid). Trailing commas are permitted before the closing delimiter, and elements may span multiple lines.

### Flat tuple (`(T1, T2, ...)`)

A fixed-arity, positional sequence of scalar values (`str`, integer, float, or `bool`) that may hold heterogeneous types.
- **Signature matching:** There is no theoretical upper limit on tuple length, provided the type signature `(T1, T2, ...)` matches the exact count, order, and type of the elements in the value.
- **Constraints:** Must be non-empty and cannot contain nested arrays or tuples.

```
# Single-line
endpoint: (str, u16) = ("localhost", 8080);

# Mutli-line
record: (str, i32, bool, f32) = (
    "sensor_a",
    -12,
    true,
    0.95,
);
```

### Flat array (`[T]`)

A homogeneous, variable-length list of scalar values (`str`, integer, float, or `bool`).
- **Type uniformity:** All elements in a flat array must match the single element type `T` declared in the annotation.
- **Constraints:** Must be non-empty, cannot contain nested arrays, and has no theoretical upper element limit.

```
# Single-line, scalar only values
flags: [bool] = [false, true, false];

# Multi-line, tupled values
hosts: [(u8, str, bool)] = [ 
	(901, "x.x.x.x", true),
	(902, "x.x.x.x", false),
	(903, "x.x.x.x", false),
];
```

## Complete example

```
# Global settings
service_name: str = "auth-gateway";
max_connections: u32 = 10_000;

[network]
bind_address: (str, u16) = ("0.0.0.0", 8443);
allowed_ports: [u16] = [80, 443, 8443];
tls_enabled: bool = true;

[metrics]
sample_rate: f64 = 0.25;
thresholds: (f32, f32, f32) = (0.5, 0.85, 0.99);
```
