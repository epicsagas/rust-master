# Programming a Guessing Game

Let's learn Rust by building a fun number guessing game! This hands-on project introduces several common Rust concepts.

## What We'll Build

A game where:
1. The program generates a random number between 1 and 100
2. The player guesses the number
3. The program gives feedback (too high, too low, or correct)
4. The game continues until the player guesses correctly

## Setting Up

Create a new project:

```bash
cargo new guessing_game
cd guessing_game
```

## Step 1: Getting User Input

Edit `src/main.rs`:

```rust
use std::io;

fn main() {
    println!("Guess the number!");
    println!("Please input your guess.");

    let mut guess = String::new();

    io::stdin()
        .read_line(&mut guess)
        .expect("Failed to read line");

    println!("You guessed: {}", guess);
}
```

### Breaking It Down

**Importing `io`:**
```rust
use std::io;
```
- Brings the `io` (input/output) library into scope
- Part of the standard library (`std`)

**Creating a Mutable Variable:**
```rust
let mut guess = String::new();
```
- `let` creates a variable
- `mut` makes it mutable (changeable)
- `String::new()` creates an empty string

**Reading Input:**
```rust
io::stdin()
    .read_line(&mut guess)
    .expect("Failed to read line");
```
- `io::stdin()` gets input from the user
- `.read_line(&mut guess)` reads a line and stores it in `guess`
- `&mut guess` is a **mutable reference** to `guess`
- `.expect()` handles potential errors

### Test It

```bash
cargo run
```

Try entering a number!

## Step 2: Generating a Random Number

We need an external **crate** (library) called `rand`.

### Add Dependency

Edit `Cargo.toml`:

```toml
[dependencies]
rand = "0.8.5"
```

### Update the Code

```rust
use std::io;
use rand::Rng;

fn main() {
    println!("Guess the number!");

    let secret_number = rand::thread_rng().gen_range(1..=100);
    println!("The secret number is: {}", secret_number);

    println!("Please input your guess.");

    let mut guess = String::new();

    io::stdin()
        .read_line(&mut guess)
        .expect("Failed to read line");

    println!("You guessed: {}", guess);
}
```

**What's New:**
- `use rand::Rng;` - Imports the random number trait
- `rand::thread_rng()` - Gets a random number generator
- `.gen_range(1..=100)` - Generates a number from 1 to 100 (inclusive)

### Build and Run

```bash
cargo run
```

## Step 3: Comparing the Guess

```rust
use std::io;
use std::cmp::Ordering;
use rand::Rng;

fn main() {
    println!("Guess the number!");

    let secret_number = rand::thread_rng().gen_range(1..=100);

    println!("Please input your guess.");

    let mut guess = String::new();

    io::stdin()
        .read_line(&mut guess)
        .expect("Failed to read line");

    let guess: u32 = guess.trim().parse().expect("Please type a number!");

    println!("You guessed: {}", guess);

    match guess.cmp(&secret_number) {
        Ordering::Less => println!("Too small!"),
        Ordering::Greater => println!("Too big!"),
        Ordering::Equal => println!("You win!"),
    }
}
```

**New Concepts:**

**Converting String to Number:**
```rust
let guess: u32 = guess.trim().parse().expect("Please type a number!");
```
- `trim()` removes whitespace
- `parse()` converts string to number
- `: u32` specifies the type (32-bit unsigned integer)

**Pattern Matching:**
```rust
match guess.cmp(&secret_number) {
    Ordering::Less => println!("Too small!"),
    Ordering::Greater => println!("Too big!"),
    Ordering::Equal => println!("You win!"),
}
```
- `match` is like a switch statement, but more powerful
- Compares using `.cmp()` (compare method)
- Handles all three possible outcomes

## Step 4: Allowing Multiple Guesses

Add a loop!

```rust
use std::io;
use std::cmp::Ordering;
use rand::Rng;

fn main() {
    println!("Guess the number!");

    let secret_number = rand::thread_rng().gen_range(1..=100);

    loop {
        println!("Please input your guess.");

        let mut guess = String::new();

        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");

        let guess: u32 = guess.trim().parse().expect("Please type a number!");

        println!("You guessed: {}", guess);

        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal => {
                println!("You win!");
                break;
            }
        }
    }
}
```

**What Changed:**
- Wrapped the guessing code in `loop {}`
- Added `break` to exit when the player wins

## Step 5: Handling Invalid Input

Make it robust:

```rust
use std::io;
use std::cmp::Ordering;
use rand::Rng;

fn main() {
    println!("Guess the number!");

    let secret_number = rand::thread_rng().gen_range(1..=100);
    println!("The secret number is: {}", secret_number);

    loop {
        println!("Please input your guess.");

        let mut guess = String::new();

        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");

        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Please enter a valid number!");
                continue;
            }
        };

        println!("You guessed: {}", guess);

        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal => {
                println!("You win!");
                break;
            }
        }
    }
}
```

**Error Handling:**
```rust
let guess: u32 = match guess.trim().parse() {
    Ok(num) => num,
    Err(_) => {
        println!("Please enter a valid number!");
        continue;
    }
};
```
- `parse()` returns a `Result` type: `Ok` or `Err`
- If `Ok`, we use the number
- If `Err`, we print a message and `continue` the loop

## Final Version

Remove the debug line that shows the secret number:

```rust
use std::io;
use std::cmp::Ordering;
use rand::Rng;

fn main() {
    println!("Guess the number!");
    println!("The secret number is between 1 and 100.");

    let secret_number = rand::thread_rng().gen_range(1..=100);

    loop {
        println!("Please input your guess.");

        let mut guess = String::new();

        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");

        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Please enter a valid number!");
                continue;
            }
        };

        println!("You guessed: {}", guess);

        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal => {
                println!("You win!");
                break;
            }
        }
    }
}
```

## What You Learned

✅ **External crates** - Using the `rand` crate
✅ **User input** - Reading from stdin
✅ **Type conversion** - String to number with `parse()`
✅ **Error handling** - Using `Result` with `match`
✅ **Loops** - Using `loop`, `break`, and `continue`
✅ **Pattern matching** - Using `match` for comparisons
✅ **References** - Using `&` for borrowing
✅ **Mutability** - Using `mut` for changeable variables

## Try These Challenges

1. Add a counter to track the number of guesses
2. Let the user choose the difficulty (range of numbers)
3. Add a "quit" option
4. Display hints every 3 wrong guesses

---

**Key Takeaways:**
- Rust makes you handle errors explicitly
- The compiler helps you write safe code
- External crates extend Rust's functionality
- Pattern matching is powerful and exhaustive
