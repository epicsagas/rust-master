# References and Borrowing

Learn how to use values without taking ownership!

## The Problem

```rust
fn main() {
    let s1 = String::from("hello");
    let len = calculate_length(s1);
    // println!("{}", s1);  // ❌ ERROR: s1 was moved!
}

fn calculate_length(s: String) -> usize {
    s.len()
}
```

## The Solution: References

```rust
fn main() {
    let s1 = String::from("hello");
    let len = calculate_length(&s1);  // Borrow with &
    println!("'{}' has length {}", s1, len);  // ✅ OK!
}

fn calculate_length(s: &String) -> usize {
    s.len()
}  // s goes out of scope, but doesn't drop the value
```

**`&s1`** creates a reference that **borrows** `s1` without taking ownership.

## The Rules of References

1. At any time, you can have **either**:
   - One mutable reference, **OR**
   - Any number of immutable references
2. References must always be valid

## Immutable References

```rust
fn main() {
    let s = String::from("hello");

    let r1 = &s;  // ✅ OK
    let r2 = &s;  // ✅ OK
    println!("{} and {}", r1, r2);
}
```

## Mutable References

```rust
fn main() {
    let mut s = String::from("hello");

    change(&mut s);  // Mutable reference

    println!("{}", s);
}

fn change(some_string: &mut String) {
    some_string.push_str(", world");
}
```

### Only One Mutable Reference at a Time

```rust
let mut s = String::from("hello");

let r1 = &mut s;
let r2 = &mut s;  // ❌ ERROR!

println!("{}, {}", r1, r2);
```

**Why?** Prevents **data races**!

### Can't Mix Mutable and Immutable

```rust
let mut s = String::from("hello");

let r1 = &s;      // ✅ OK
let r2 = &s;      // ✅ OK
let r3 = &mut s;  // ❌ ERROR!

println!("{}, {}, and {}", r1, r2, r3);
```

### Scope Allows Multiple Mutable References

```rust
let mut s = String::from("hello");

{
    let r1 = &mut s;
}  // r1 goes out of scope

let r2 = &mut s;  // ✅ OK
```

### Non-Lexical Lifetimes (NLL)

```rust
let mut s = String::from("hello");

let r1 = &s;
let r2 = &s;
println!("{} and {}", r1, r2);
// r1 and r2 are no longer used after this point

let r3 = &mut s;  // ✅ OK!
println!("{}", r3);
```

## Dangling References

Rust prevents dangling pointers:

```rust
fn dangle() -> &String {  // ❌ ERROR!
    let s = String::from("hello");
    &s
}  // s is dropped, reference would be invalid
```

**Solution:** Return the value directly (transfer ownership):

```rust
fn no_dangle() -> String {  // ✅ OK
    let s = String::from("hello");
    s  // Ownership moved out
}
```

## Quick Reference Chart

| Type | Syntax | Mutability | Count |
|------|--------|------------|-------|
| Immutable reference | `&T` | Read-only | Multiple |
| Mutable reference | `&mut T` | Read-write | One at a time |

---

**Key Takeaways:**
- References let you borrow values without taking ownership
- `&` creates immutable references
- `&mut` creates mutable references
- Only one mutable reference OR many immutable references
- References must always be valid (no dangling references)
