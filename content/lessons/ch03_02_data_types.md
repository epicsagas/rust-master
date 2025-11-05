# Data Types

Rust is a **statically typed** language - it must know the types of all variables at compile time.

## Scalar Types

Scalar types represent a single value. Rust has four primary scalar types:

### 1. Integers

**Signed integers** (can be negative):
| Length | Type | Range |
|--------|------|-------|
| 8-bit | `i8` | -128 to 127 |
| 16-bit | `i16` | -32,768 to 32,767 |
| 32-bit | `i32` | -2,147,483,648 to 2,147,483,647 |
| 64-bit | `i64` | -9,223,372,036,854,775,808 to 9,223,372,036,854,775,807 |
| 128-bit | `i128` | Very large range |
| arch | `isize` | Depends on architecture (32 or 64 bit) |

**Unsigned integers** (positive only):
| Length | Type | Range |
|--------|------|-------|
| 8-bit | `u8` | 0 to 255 |
| 16-bit | `u16` | 0 to 65,535 |
| 32-bit | `u32` | 0 to 4,294,967,295 |
| 64-bit | `u64` | 0 to 18,446,744,073,709,551,615 |
| 128-bit | `u128` | Very large range |
| arch | `usize` | Depends on architecture |

```rust
let a: u8 = 255;
let b: i32 = -50;
let c = 42; // Default: i32
```

**Number literals:**
```rust
let decimal = 98_222;       // Underscore for readability
let hex = 0xff;             // Hexadecimal
let octal = 0o77;           // Octal
let binary = 0b1111_0000;   // Binary
let byte = b'A';            // Byte (u8 only)
```

### 2. Floating-Point Numbers

```rust
let x = 2.0;      // f64 (default)
let y: f32 = 3.0; // f32
```

- `f32` - 32-bit (single precision)
- `f64` - 64-bit (double precision) - **default and recommended**

### 3. Boolean

```rust
let t = true;
let f: bool = false;
```

### 4. Character

```rust
let c = 'z';
let z: char = 'ℤ';
let heart_eyed_cat = '😻';
```

- Uses **single quotes** (double quotes are for strings)
- Represents a Unicode Scalar Value
- 4 bytes in size

## Compound Types

Compound types can group multiple values.

### Tuples

Fixed-length collections of values with different types:

```rust
fn main() {
    let tup: (i32, f64, u8) = (500, 6.4, 1);

    // Destructuring
    let (x, y, z) = tup;
    println!("The value of y is: {}", y);

    // Access by index
    let five_hundred = tup.0;
    let six_point_four = tup.1;
    let one = tup.2;
}
```

**Unit tuple** (empty tuple):
```rust
let unit = ();  // Used for "no value"
```

### Arrays

Fixed-length collections of values with the **same type**:

```rust
let a = [1, 2, 3, 4, 5];
let months = ["January", "February", "March"];

// Specify type and length
let a: [i32; 5] = [1, 2, 3, 4, 5];

// Initialize with same value
let a = [3; 5];  // [3, 3, 3, 3, 3]

// Access elements
let first = a[0];
let second = a[1];
```

**Arrays vs Vectors:**
- **Arrays**: Fixed size, stack-allocated
- **Vectors**: Dynamic size, heap-allocated (covered later)

## Type Annotations

Rust can usually **infer** types, but sometimes you need to specify:

```rust
let guess: u32 = "42".parse().expect("Not a number!");
```

Without `: u32`, this would error because `parse()` could return many types.

## Type Conversion

Rust doesn't do implicit conversions. Use `as` for explicit casting:

```rust
let x = 10;
let y = x as f64 / 3.0; // Convert i32 to f64
```

## Numeric Operations

```rust
// Addition
let sum = 5 + 10;

// Subtraction
let difference = 95.5 - 4.3;

// Multiplication
let product = 4 * 30;

// Division
let quotient = 56.7 / 32.2;
let truncated = 5 / 3; // Results in 1 (integer division)

// Remainder
let remainder = 43 % 5;
```

## Common Mistakes

❌ **Integer overflow**:
```rust
let x: u8 = 255;
// x = x + 1;  // Panic in debug mode!
```

❌ **Array out of bounds**:
```rust
let a = [1, 2, 3];
// let element = a[10];  // Panic at runtime!
```

✅ **Safe alternatives**:
```rust
let x: u8 = 255;
let y = x.checked_add(1);  // Returns Option<u8>

let a = [1, 2, 3];
let element = a.get(10);   // Returns Option<&i32>
```

---

**Key Takeaways:**
- Rust is statically typed
- `i32` and `f64` are the defaults
- Arrays are fixed-size, same-type collections
- Tuples are fixed-size, different-type collections
- Use explicit type conversion with `as`
