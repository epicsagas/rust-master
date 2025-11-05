# Hello, Cargo!

Cargo is Rust's build system and package manager. It handles building your code, downloading dependencies, and much more.

## Why Cargo?

While `rustc` works for simple programs, real projects need:
- Dependency management
- Build automation
- Testing infrastructure
- Documentation generation

Cargo handles all of this!

## Creating a Project with Cargo

```bash
cargo new hello_cargo
cd hello_cargo
```

This creates:
```
hello_cargo/
├── Cargo.toml
└── src/
    └── main.rs
```

## Cargo.toml - The Manifest File

```toml
[package]
name = "hello_cargo"
version = "0.1.0"
edition = "2024"

[dependencies]
```

- **TOML** = Tom's Obvious, Minimal Language
- Contains project metadata
- Lists dependencies
- Specifies Rust edition

## The src Directory

Cargo expects source code in the `src/` directory:
- `src/main.rs` for binary programs
- `src/lib.rs` for libraries

## Building with Cargo

### Development Build

```bash
cargo build
```

- Creates executable in `target/debug/`
- Includes debug symbols
- Faster compilation, slower execution

### Release Build

```bash
cargo build --release
```

- Creates executable in `target/release/`
- Optimized for speed
- Slower compilation, faster execution

## Running with Cargo

Instead of building then running separately:

```bash
cargo run
```

This:
1. Compiles your code (if needed)
2. Runs the executable
3. Displays output

## Checking Your Code

```bash
cargo check
```

- Checks if code compiles
- Much faster than `cargo build`
- Doesn't produce an executable
- Great for quick error checking!

## Cargo Workflow

Typical development cycle:

1. **Write code**
2. **Check it:** `cargo check`
3. **Run it:** `cargo run`
4. **Build release:** `cargo build --release` (when done)

## Adding Dependencies

Edit `Cargo.toml`:

```toml
[dependencies]
rand = "0.8.5"
```

Then:

```bash
cargo build
```

Cargo automatically:
1. Downloads the dependency
2. Compiles it
3. Links it to your project

## Your First Cargo Project

Try this:

```rust
// src/main.rs
fn main() {
    println!("Hello, Cargo!");
    println!("Project structure makes sense now!");
}
```

Run it:
```bash
cargo run
```

## Cargo Commands Cheat Sheet

| Command | Purpose |
|---------|---------|
| `cargo new <name>` | Create a new project |
| `cargo build` | Build the project |
| `cargo run` | Build and run |
| `cargo check` | Check for errors (fast) |
| `cargo test` | Run tests |
| `cargo doc` | Generate documentation |
| `cargo clean` | Remove build artifacts |
| `cargo update` | Update dependencies |

## Git Integration

`cargo new` automatically:
- Initializes a Git repository
- Creates a `.gitignore` file
- Excludes the `target/` directory

Skip Git initialization:
```bash
cargo new --vcs none project_name
```

## Advantages Over rustc

Using Cargo instead of `rustc` directly:

✅ Consistent project structure
✅ Easy dependency management
✅ Simple build commands
✅ Integrated testing
✅ Documentation generation
✅ Publishing to crates.io

## Try It Yourself

1. Create a new Cargo project
2. Add a function that returns a greeting
3. Call it from `main()`
4. Use `cargo check` to verify
5. Run it with `cargo run`

Example:
```rust
fn greet(name: &str) -> String {
    format!("Hello, {}!", name)
}

fn main() {
    let message = greet("Cargo");
    println!("{}", message);
}
```

---

**Key Takeaways:**
- Cargo is Rust's build system and package manager
- `cargo new` creates a new project
- `cargo check` quickly checks for errors
- `cargo run` builds and runs your program
- `cargo build --release` creates optimized builds
- `Cargo.toml` manages project metadata and dependencies
