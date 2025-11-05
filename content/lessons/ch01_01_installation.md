# Installation

Welcome to Rust! This lesson will guide you through installing Rust on your system.

## Installing Rust with rustup

The recommended way to install Rust is through `rustup`, the Rust toolchain installer.

### On Linux and macOS

Open a terminal and run:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

### On Windows

Download and run the installer from: https://rustup.rs

## Verifying Installation

After installation, verify that Rust is installed correctly:

```bash
rustc --version
```

You should see output like:
```
rustc 1.85.0 (abcd1234 2025-02-17)
```

## Updating Rust

To update Rust to the latest version:

```bash
rustup update
```

## Components

Rust installation includes:

1. **rustc** - The Rust compiler
2. **cargo** - Rust's package manager and build tool
3. **rustup** - The toolchain manager

## Local Documentation

Rust comes with offline documentation. To open it:

```bash
rustup doc
```

## Next Steps

Now that you have Rust installed, you're ready to write your first Rust program!

---

**Key Takeaways:**
- Use `rustup` to install and manage Rust
- Verify installation with `rustc --version`
- Update regularly with `rustup update`
- Access offline docs with `rustup doc`
