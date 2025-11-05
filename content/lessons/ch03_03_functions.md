# Functions

Functions are the building blocks of Rust code. Let's learn how to define and use them!

## Defining Functions

```rust
fn main() {
    println!("Hello, world!");
    another_function();
}

fn another_function() {
    println!("Another function.");
}
```

**Function syntax:**
- `fn` keyword
- Function name in `snake_case`
- Parentheses `()`
- Curly braces `{}`

## Parameters

```rust
fn main() {
    print_labeled_measurement(5, 'h');
}

fn print_labeled_measurement(value: i32, unit_label: char) {
    println!("The measurement is: {value}{unit_label}");
}
```

**Must specify types** for each parameter!

## Return Values

```rust
fn five() -> i32 {
    5  // No semicolon = return value
}

fn main() {
    let x = five();
    println!("The value of x is: {x}");
}
```

### Expressions vs Statements

**Statement** (no return value):
```rust
let x = 6;  // Statement ends with ;
```

**Expression** (has return value):
```rust
{
    let x = 3;
    x + 1  // No semicolon = expression
}
```

```rust
fn plus_one(x: i32) -> i32 {
    x + 1  // Expression, returns value
}

fn plus_one_wrong(x: i32) -> i32 {
    x + 1;  // ❌ Statement, doesn't return!
}
```

## Early Returns

```rust
fn divide(x: f64, y: f64) -> f64 {
    if y == 0.0 {
        return 0.0;  // Early return
    }
    x / y
}
```

---

**Key Takeaways:**
- Functions use `fn` keyword
- Parameters must have type annotations
- Return type specified with `->`
- Last expression is the return value (no `;`)
- Use `return` for early returns
