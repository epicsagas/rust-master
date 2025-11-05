# 🦀 Rust Master - Interactive Rust Learning System

A comprehensive, interactive learning system for mastering Rust based on the official [Rust Programming Language Book](https://doc.rust-lang.org/book/).

## ✨ Features

- 📚 **Complete Curriculum**: All 21 chapters from the official Rust book
- 🎯 **Interactive Learning**: Navigate lessons, track progress, and practice coding
- 💻 **Hands-on Exercises**: Code challenges with automatic testing
- 📊 **Progress Tracking**: Monitor your learning journey with detailed statistics
- 🏆 **Achievements**: Earn badges as you master Rust concepts
- 🎨 **Beautiful CLI**: Colorful, user-friendly terminal interface
- 💾 **Persistent Progress**: Your progress is automatically saved locally

## 🚀 Quick Start

### Installation

1. **Install Rust** (if you haven't already):
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```

2. **Clone this repository**:
   ```bash
   git clone <repository-url>
   cd rust-master
   ```

3. **Build the project**:
   ```bash
   cargo build --release
   ```

4. **Run the application**:
   ```bash
   cargo run --release
   ```

   Or install it globally:
   ```bash
   cargo install --path .
   rust-master
   ```

## 📖 Usage

### Interactive Mode (Default)

Simply run without arguments to enter interactive mode:

```bash
rust-master
```

This launches the main menu where you can:
- Browse all chapters
- Continue from where you left off
- Practice exercises
- Take quizzes
- View your progress

### Command Line Interface

#### List all chapters
```bash
rust-master list
```

#### List with detailed information
```bash
rust-master list --detailed
```

#### View a specific lesson
```bash
rust-master lesson ch01_01
```

#### View your progress
```bash
rust-master progress
```

#### View detailed progress with achievements
```bash
rust-master progress --detailed
```

#### Start learning from a specific chapter
```bash
rust-master learn --chapter ch04
```

#### Practice exercises
```bash
rust-master exercise ch03_01
```

#### Take a quiz
```bash
rust-master quiz ch02_01
```

#### Search for topics
```bash
rust-master search "ownership"
```

#### Reset your progress
```bash
rust-master reset
```

## 📚 Curriculum Overview

The learning path covers all essential Rust concepts:

### 🟢 Beginner (Chapters 1-3)
1. **Getting Started** - Installation and first programs
2. **Programming a Guessing Game** - Hands-on introduction
3. **Common Programming Concepts** - Variables, types, functions, control flow

### 🟡 Intermediate (Chapters 4-11)
4. **Understanding Ownership** - Rust's unique feature
5. **Using Structs** - Custom data types
6. **Enums and Pattern Matching** - Powerful type system
7. **Managing Growing Projects** - Modules, packages, crates
8. **Common Collections** - Vectors, strings, hash maps
9. **Error Handling** - Result and Option types
10. **Generic Types, Traits, and Lifetimes** - Flexible code
11. **Writing Automated Tests** - Testing your programs

### 🔴 Advanced (Chapters 12-21)
12. **I/O Project** - Build a grep-like tool
13. **Functional Language Features** - Closures and iterators
14. **More about Cargo and Crates.io** - Publishing crates
15. **Smart Pointers** - Box, Rc, RefCell
16. **Fearless Concurrency** - Safe concurrent programming
17. **Async Programming** - Asynchronous Rust
18. **Object-Oriented Programming** - OOP patterns in Rust
19. **Patterns and Matching** - Advanced pattern matching
20. **Advanced Features** - Unsafe Rust, macros, and more
21. **Final Project** - Multithreaded web server

## 🎯 Learning Features

### Lessons
- Comprehensive explanations based on the official Rust book
- Code examples with syntax highlighting
- Key concepts highlighted for each lesson
- Estimated completion time

### Exercises
- **Coding**: Write Rust code from scratch
- **Fix the Bug**: Debug existing code
- **Fill in the Blanks**: Complete partial implementations
- **Refactor Code**: Improve code quality
- **Implement Trait**: Practice trait implementation

### Quizzes
- Multiple choice questions
- True/false questions
- Code output prediction
- Multiple select questions

### Progress Tracking
- Lessons completed
- Exercises solved
- Quiz scores
- Total study time
- Learning streak
- Achievements earned

## 🗂️ Project Structure

```
rust-master/
├── src/
│   ├── cli/              # Command-line interface
│   │   ├── commands.rs   # Command handlers
│   │   ├── display.rs    # Terminal UI
│   │   └── mod.rs        # CLI definition
│   ├── core/             # Core functionality
│   │   ├── curriculum.rs # Course structure
│   │   ├── lesson_renderer.rs
│   │   ├── exercise_runner.rs
│   │   ├── quiz_engine.rs
│   │   └── progress_manager.rs
│   ├── models/           # Data models
│   │   ├── lesson.rs
│   │   ├── exercise.rs
│   │   ├── quiz.rs
│   │   └── progress.rs
│   └── main.rs
├── content/
│   ├── lessons/          # Lesson markdown files
│   ├── exercises/        # Exercise definitions
│   ├── projects/         # Hands-on projects
│   └── quizzes/          # Quiz questions
├── Cargo.toml
└── README.md
```

## 🛠️ Technologies Used

- **clap** - Command-line argument parsing
- **colored** - Terminal colors
- **serde** - Serialization/deserialization
- **comfy-table** - Beautiful tables
- **indicatif** - Progress bars
- **dialoguer** - Interactive prompts
- **chrono** - Date and time
- **anyhow** - Error handling

## 📊 Data Storage

Your progress is automatically saved locally at:

- **Linux**: `~/.local/share/RustMaster/`
- **macOS**: `~/Library/Application Support/com.rustmaster.RustMaster/`
- **Windows**: `C:\Users\<username>\AppData\Roaming\rustmaster\RustMaster\`

## 🤝 Contributing

Contributions are welcome! Here's how you can help:

1. **Add more lessons**: Expand existing chapters
2. **Create exercises**: Design coding challenges
3. **Write quizzes**: Create assessment questions
4. **Improve documentation**: Enhance explanations
5. **Fix bugs**: Report and fix issues
6. **Add features**: Suggest new functionality

## 📝 License

This project is created for educational purposes based on the official Rust documentation, which is licensed under MIT and Apache 2.0 licenses.

## 🙏 Acknowledgments

- The Rust Team for the excellent [Rust Book](https://doc.rust-lang.org/book/)
- Steve Klabnik and Carol Nichols for their work on the Rust Book
- The Rust community for continuous support and contributions

## 🎓 Learning Tips

1. **Go at your own pace** - There's no rush
2. **Practice regularly** - Consistency is key
3. **Do the exercises** - Hands-on practice solidifies learning
4. **Read the official docs** - Complement this tool with the official Rust book
5. **Join the community** - Engage with other Rust learners
6. **Build projects** - Apply what you learn to real projects

## 📞 Support

- 📖 [Official Rust Book](https://doc.rust-lang.org/book/)
- 💬 [Rust Community Discord](https://discord.gg/rust-lang)
- 🦀 [Rust Users Forum](https://users.rust-lang.org/)
- 📚 [Rust by Example](https://doc.rust-lang.org/rust-by-example/)

---

**Happy Learning! 🦀**

Start your Rust mastery journey today with:
```bash
cargo run
```
