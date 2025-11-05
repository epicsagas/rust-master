# The Slice Type

Slices let you reference a contiguous sequence of elements in a collection.

## The Problem: String Indices

```rust
fn first_word(s: &String) -> usize {
    let bytes = s.as_bytes();

    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return i;
        }
    }

    s.len()
}

fn main() {
    let mut s = String::from("hello world");
    let word = first_word(&s);  // word = 5

    s.clear();  // Empties the string

    // word still has the value 5, but s is now empty!
}
```

## The Solution: String Slices

```rust
let s = String::from("hello world");

let hello = &s[0..5];   // "hello"
let world = &s[6..11];  // "world"
```

### Slice Syntax

```rust
let s = String::from("hello");

let slice = &s[0..2];   // "he"
let slice = &s[..2];    // Same as above

let len = s.len();
let slice = &s[3..len]; // "lo"
let slice = &s[3..];    // Same as above

let slice = &s[0..len]; // "hello"
let slice = &s[..];     // Same as above
```

## String Slices as Function Parameters

```rust
fn first_word(s: &str) -> &str {
    let bytes = s.as_bytes();

    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &s[0..i];
        }
    }

    &s[..]
}

fn main() {
    let my_string = String::from("hello world");

    // Works on String slices
    let word = first_word(&my_string[0..6]);
    let word = first_word(&my_string[..]);

    // Also works on String references
    let word = first_word(&my_string);

    // And on string literals
    let my_string_literal = "hello world";
    let word = first_word(&my_string_literal[0..6]);
    let word = first_word(&my_string_literal[..]);
    let word = first_word(my_string_literal);
}
```

## `String` vs `&str`

**`String`:**
- Owned string
- Mutable
- Heap-allocated
- Growable

**`&str`:**
- String slice (reference)
- Immutable
- Can point to stack or heap
- Fixed size

```rust
let s = String::from("hello");  // String (owned)
let slice: &str = &s[..];       // &str (borrowed)
let literal: &str = "hello";    // &str (literal)
```

## Other Slices

Slices work with any collection:

```rust
let a = [1, 2, 3, 4, 5];

let slice = &a[1..3];  // &[i32]
assert_eq!(slice, &[2, 3]);
```

---

**Key Takeaways:**
- Slices let you reference part of a collection
- String slices are `&str` type
- Use `&str` in function parameters for flexibility
- Slices prevent synchronization bugs
- Slices work with arrays and other collections
