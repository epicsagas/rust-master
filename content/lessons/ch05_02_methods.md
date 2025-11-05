# Method Syntax

Methods are functions defined within the context of a struct.

## Defining Methods

```rust
#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    fn area(&self) -> u32 {
        self.width * self.height
    }

    fn can_hold(&self, other: &Rectangle) -> bool {
        self.width > other.width && self.height > other.height
    }
}

fn main() {
    let rect1 = Rectangle {
        width: 30,
        height: 50,
    };

    println!("Area: {}", rect1.area());
}
```

## The `self` Parameter

- `&self` - Borrow immutably
- `&mut self` - Borrow mutably  
- `self` - Take ownership (rare)

## Associated Functions

Functions in `impl` blocks that don't take `self`:

```rust
impl Rectangle {
    fn square(size: u32) -> Self {
        Self {
            width: size,
            height: size,
        }
    }
}

let sq = Rectangle::square(3);
```

## Multiple `impl` Blocks

```rust
impl Rectangle {
    fn area(&self) -> u32 {
        self.width * self.height
    }
}

impl Rectangle {
    fn can_hold(&self, other: &Rectangle) -> bool {
        self.width > other.width && self.height > other.height
    }
}
```

---

**Key Takeaways:**
- Methods are defined in `impl` blocks
- First parameter is always some form of `self`
- Use `&self` for borrowing
- Associated functions don't take `self` (like constructors)
- Use `::` syntax to call associated functions
