# Defining and Instantiating Structs

Structs let you create custom data types by combining multiple related values.

## Defining a Struct

```rust
struct User {
    active: bool,
    username: String,
    email: String,
    sign_in_count: u64,
}
```

## Creating an Instance

```rust
fn main() {
    let user1 = User {
        active: true,
        username: String::from("someusername123"),
        email: String::from("someone@example.com"),
        sign_in_count: 1,
    };
}
```

## Accessing Fields

```rust
let mut user1 = User {
    email: String::from("someone@example.com"),
    username: String::from("someusername123"),
    active: true,
    sign_in_count: 1,
};

user1.email = String::from("anotheremail@example.com");
```

**Note:** The entire struct must be mutable; Rust doesn't allow marking individual fields.

## Field Init Shorthand

```rust
fn build_user(email: String, username: String) -> User {
    User {
        email,      // Same as: email: email,
        username,   // Same as: username: username,
        active: true,
        sign_in_count: 1,
    }
}
```

## Struct Update Syntax

```rust
let user2 = User {
    email: String::from("another@example.com"),
    ..user1  // Copy remaining fields from user1
};
```

## Tuple Structs

```rust
struct Color(i32, i32, i32);
struct Point(i32, i32, i32);

let black = Color(0, 0, 0);
let origin = Point(0, 0, 0);
```

## Unit-Like Structs

```rust
struct AlwaysEqual;

let subject = AlwaysEqual;
```

---

**Key Takeaways:**
- Structs group related data
- Use field init shorthand when variable names match
- Struct update syntax creates new instances from existing ones
- Tuple structs are useful for simple types
- Unit structs are useful for implementing traits
