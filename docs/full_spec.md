### Comments

```
# Full line comment
key = "value" # Inline comment
```

### Key

```
key = "value"

# Can only be composed of (a-z), (A-Z), (0-9), ('-', '_')
```

### Values

#### `String`

```
key: str = "value" # TODO: explain and list available escape sequence
key: str = 'value' # TODO: explain exact byte matching and wether \' is allowed or not
```

- Expected under the UTF-8 standard

#### `Integer` 

```
signed_value: i32 = -42 
unsigned_value: u32 = 42
```
- Signed integers exist under the following size: `i8`, `i16`, `i32`, `i64`, `i128`
- Unsigned integers exist under the following size: `u8`, `u16`, `u32`, `u64`, `u128`

#### `Float`
```
float_32bit: f32 = 0.42
float_64bit: f64 = 0.42
```
- Expected under the `IEEE-754` standard

#### `Boolean`
```
key: bool = false
```

#### `Flat array` (not confirmed)
```
key: [str] = ["value1", "value2", "value3"]
```
- Can contain string, integer, float and boolean only
- Does not have theorical element limit
- Cannot be nested

#### `Flat tuple` (not confirmed)
```
key: (str, bool) = ("value", true)
```
- Can contain string, integer, float and boolean only, cannot be nested
- Does not have theorical element limit
