# What is Ownership?

Ownership is Rust's most unique feature, enabling memory safety without a garbage collector.

## The Three Rules of Ownership

1. Each value in Rust has an **owner**
2. There can only be **one owner** at a time
3. When the owner goes out of scope, the value is **dropped**

## The Stack and the Heap

**Stack:**
- Fast, fixed-size data
- LIFO (Last In, First Out)
- Data with known, fixed size

**Heap:**
- Slower, dynamic data
- Data with unknown or changing size
- Requires allocation

## Variable Scope

```rust
{                      // s is not valid here
    let s = "hello";   // s is valid from this point forward

    // do stuff with s
}                      // s is no longer valid
```

## The `String` Type

```rust
let s = String::from("hello");
```

Unlike string literals (`"hello"`), `String`:
- Can be mutated
- Is allocated on the heap
- Can grow in size

```rust
let mut s = String::from("hello");
s.push_str(", world!");
println!("{}", s);
```

## Move Semantics

```rust
let s1 = String::from("hello");
let s2 = s1;  // s1 is moved to s2

println!("{}, world!", s1);  // ❌ ERROR: s1 no longer valid
```

**Why?** To prevent double-free errors!

### Visualizing Move

Before move:
```
s1 → [ptr, len, capacity] → "hello" (heap)
```

After `let s2 = s1`:
```
s1 → [invalid]
s2 → [ptr, len, capacity] → "hello" (heap)
```

## Clone (Deep Copy)

```rust
let s1 = String::from("hello");
let s2 = s1.clone();  // Deep copy

println!("s1 = {}, s2 = {}", s1, s2);  // ✅ OK
```

## Copy Trait

Simple types on the stack implement `Copy`:

```rust
let x = 5;
let y = x;  // Copy, not move

println!("x = {}, y = {}", x, y);  // ✅ OK
```

**Types with `Copy` trait:**
- All integers
- Booleans
- Floating-point numbers
- Characters
- Tuples (if all elements have `Copy`)

## Ownership and Functions

```rust
fn main() {
    let s = String::from("hello");
    takes_ownership(s);  // s is moved
    // println!("{}", s);  // ❌ ERROR

    let x = 5;
    makes_copy(x);  // x is copied
    println!("{}", x);  // ✅ OK
}

fn takes_ownership(some_string: String) {
    println!("{}", some_string);
}  // some_string dropped here

fn makes_copy(some_integer: i32) {
    println!("{}", some_integer);
}
```

## Return Values and Scope

```rust
fn main() {
    let s1 = gives_ownership();
    let s2 = String::from("hello");
    let s3 = takes_and_gives_back(s2);
}

fn gives_ownership() -> String {
    let some_string = String::from("yours");
    some_string  // Ownership moved out
}

fn takes_and_gives_back(a_string: String) -> String {
    a_string  // Ownership moved in and out
}
```

---

**Key Takeaways:**
- Each value has one owner
- Assignment moves ownership (for heap data)
- Stack data is copied automatically
- Ownership is transferred to/from functions
- Values are dropped when owner goes out of scope
