# Variables and Mutability

Learn how Rust handles variables, mutability, constants, and shadowing.

## Variables Are Immutable by Default

In Rust, variables are **immutable** by default. This is a key safety feature!

```rust
fn main() {
    let x = 5;
    println!("The value of x is: {}", x);

    x = 6; // ❌ ERROR: cannot assign twice to immutable variable
    println!("The value of x is: {}", x);
}
```

This code **won't compile**! Rust prevents you from accidentally changing values.

## Making Variables Mutable

Use the `mut` keyword:

```rust
fn main() {
    let mut x = 5;
    println!("The value of x is: {}", x);

    x = 6; // ✅ OK: x is mutable
    println!("The value of x is: {}", x);
}
```

Output:
```
The value of x is: 5
The value of x is: 6
```

### Why Immutability by Default?

**Benefits:**
- ✅ **Safety** - Prevents accidental changes
- ✅ **Concurrency** - Easier to reason about in multi-threaded code
- ✅ **Performance** - Compiler can optimize better
- ✅ **Clarity** - Intent is clear when something can change

Use `mut` only when you need to modify a value!

## Constants

Constants are **always** immutable and must be type-annotated:

```rust
const THREE_HOURS_IN_SECONDS: u32 = 60 * 60 * 3;

fn main() {
    println!("Three hours = {} seconds", THREE_HOURS_IN_SECONDS);
}
```

### Constants vs Immutable Variables

| Feature | Immutable Variable | Constant |
|---------|-------------------|----------|
| Keyword | `let` | `const` |
| Type annotation | Optional | **Required** |
| Mutability | Can't use `mut` | Always immutable |
| Scope | Any | Any |
| Set at runtime? | ✅ Yes | ❌ No (compile-time only) |
| Naming convention | snake_case | SCREAMING_SNAKE_CASE |

**Examples:**

```rust
// ✅ Valid constant (compile-time value)
const MAX_POINTS: u32 = 100_000;

// ❌ Invalid constant (runtime value)
const TIMESTAMP: u32 = get_current_time(); // Error!

// ✅ Valid variable (runtime value)
let timestamp = get_current_time();
```

### When to Use Constants

Use constants for:
- Magic numbers that don't change
- Configuration values
- Mathematical constants
- Values known at compile time

```rust
const PI: f64 = 3.14159265359;
const MAX_PLAYERS: u32 = 10;
const APP_VERSION: &str = "1.0.0";
```

## Shadowing

You can declare a new variable with the **same name** as a previous variable:

```rust
fn main() {
    let x = 5;

    let x = x + 1; // Shadows the previous x

    {
        let x = x * 2; // Shadows x in this scope
        println!("The value of x in the inner scope is: {}", x);
    }

    println!("The value of x is: {}", x);
}
```

Output:
```
The value of x in the inner scope is: 12
The value of x is: 6
```

### Shadowing vs Mutability

**Shadowing** creates a **new variable**:

```rust
let spaces = "   ";
let spaces = spaces.len(); // ✅ OK: Different type
```

**Mutability** modifies the **same variable**:

```rust
let mut spaces = "   ";
spaces = spaces.len(); // ❌ ERROR: Can't change type
```

### Benefits of Shadowing

1. **Transform values** without `mut`:
```rust
let guess = "42";
let guess = guess.parse::<u32>().expect("Not a number!");
```

2. **Change types**:
```rust
let x = 5;
let x = "hello"; // ✅ OK: New variable
```

3. **Reuse meaningful names**:
```rust
let width = calculate_width();
let width = width * 2; // Transform width
```

## Common Patterns

### Configuration with Constants

```rust
const MAX_HP: u32 = 100;
const DAMAGE: u32 = 10;

fn main() {
    let mut player_hp = MAX_HP;
    player_hp -= DAMAGE;
    println!("Player HP: {}", player_hp);
}
```

### Type Conversion with Shadowing

```rust
fn main() {
    let guess = "42";
    let guess: u32 = guess.parse().expect("Not a number!");
    let guess = guess * 2; // Now it's a number
    println!("Doubled guess: {}", guess);
}
```

### Scoped Transformations

```rust
fn main() {
    let x = 5;

    // Temporary transformation
    {
        let x = x * x;
        println!("x squared: {}", x);
    }

    // Original value still available
    println!("Original x: {}", x);
}
```

## Best Practices

✅ **DO:**
- Use immutable variables by default
- Add `mut` only when necessary
- Use constants for truly constant values
- Shadow for type transformations

❌ **DON'T:**
- Overuse `mut` "just in case"
- Use constants for runtime values
- Shadow excessively in the same scope

## Quick Reference

```rust
// Immutable variable
let x = 5;

// Mutable variable
let mut x = 5;
x = 6;

// Constant
const MAX_POINTS: u32 = 100_000;

// Shadowing
let x = 5;
let x = x + 1;  // New variable

// Shadowing with type change
let spaces = "   ";
let spaces = spaces.len();
```

---

**Key Takeaways:**
- Variables are immutable by default in Rust
- Use `mut` to make variables mutable
- Constants are always immutable and require type annotations
- Shadowing lets you reuse names and transform values
- This design prevents bugs and improves code safety
