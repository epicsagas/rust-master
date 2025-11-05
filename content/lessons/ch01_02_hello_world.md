# Hello, World!

Let's write your first Rust program - the traditional "Hello, World!"

## Creating a Project Directory

First, create a directory for your Rust projects:

```bash
mkdir ~/rust_projects
cd ~/rust_projects
mkdir hello_world
cd hello_world
```

## Writing Your First Program

Create a file named `main.rs`:

```rust
fn main() {
    println!("Hello, world!");
}
```

## Anatomy of the Program

Let's break down what each part does:

### The main Function

```rust
fn main() {
    // Code goes here
}
```

- `fn` declares a new function
- `main` is special - it's the first code that runs in every Rust program
- `()` indicates no parameters
- `{}` contains the function body

### The println! Macro

```rust
println!("Hello, world!");
```

- `println!` is a **macro** (note the `!`)
- It prints text to the console
- The `!` means it's a macro, not a function
- Strings are enclosed in double quotes `""`
- Lines end with semicolons `;`

## Compiling and Running

### Step 1: Compile

```bash
rustc main.rs
```

This creates an executable file named `main` (or `main.exe` on Windows).

### Step 2: Run

```bash
./main  # On Linux/macOS
main.exe  # On Windows
```

You should see:
```
Hello, world!
```

## Compilation is Separate

Unlike Python or JavaScript, Rust is a **compiled language**:

1. You compile the code first
2. Then run the executable
3. You can share the executable without sharing source code

## Common Mistakes

❌ **Forgetting the semicolon:**
```rust
println!("Hello, world!")  // Error!
```

❌ **Using `println` without `!`:**
```rust
println("Hello, world!");  // Error! It's a macro, not a function
```

✅ **Correct:**
```rust
println!("Hello, world!");
```

## Try It Yourself

Modify your program to:
1. Print your name
2. Print multiple lines
3. Use `\n` for a new line within a string

Example:
```rust
fn main() {
    println!("Hello, Rust!");
    println!("My name is Alice");
    println!("First line\nSecond line");
}
```

---

**Key Takeaways:**
- `fn main()` is the entry point of every Rust program
- `println!` is a macro (note the `!`)
- Compile with `rustc filename.rs`
- Rust is a compiled language - compilation and execution are separate steps
