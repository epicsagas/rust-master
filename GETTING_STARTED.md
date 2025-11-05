# Getting Started with Rust Master

Welcome to **Rust Master** - your comprehensive interactive learning system for mastering Rust!

## 🚀 Quick Start

### 1. Build the Application

```bash
cargo build --release
```

### 2. Run Your First Command

```bash
# View all chapters
./target/release/rust-master list

# Start interactive learning
./target/release/rust-master

# View a specific lesson
./target/release/rust-master lesson ch01_01
```

## 📚 Learning Path

### Step 1: Installation (Chapter 1)
Start with the basics:
```bash
./target/release/rust-master lesson ch01_01  # Installation
./target/release/rust-master lesson ch01_02  # Hello, World!
./target/release/rust-master lesson ch01_03  # Hello, Cargo!
```

### Step 2: Build Your First Program (Chapter 2)
```bash
./target/release/rust-master lesson ch02_01  # Guessing Game
```

### Step 3: Learn Core Concepts (Chapter 3)
```bash
./target/release/rust-master lesson ch03_01  # Variables
./target/release/rust-master lesson ch03_02  # Data Types
./target/release/rust-master lesson ch03_03  # Functions
./target/release/rust-master lesson ch03_04  # Control Flow
```

### Step 4: Master Ownership (Chapter 4)
This is Rust's unique feature!
```bash
./target/release/rust-master lesson ch04_01  # Ownership
./target/release/rust-master lesson ch04_02  # References
./target/release/rust-master lesson ch04_03  # Slices
```

### Step 5: Continue Through All 21 Chapters
Use the interactive mode to navigate:
```bash
./target/release/rust-master
```

## 🎯 Interactive Mode

The interactive mode provides a menu-driven interface:

```
🎓 Main Menu
  [1] Browse Chapters - View all available chapters
  [2] Continue Learning - Resume from where you left off
  [3] Practice Exercises - Work on coding exercises
  [4] Take a Quiz - Test your knowledge
  [5] View Progress - See your learning statistics
  [6] Search Topics - Find specific lessons
  [0] Exit - Quit the program
```

## 📊 Tracking Your Progress

### View Progress
```bash
./target/release/rust-master progress
```

### View Detailed Progress
```bash
./target/release/rust-master progress --detailed
```

Your progress includes:
- ✅ Lessons completed
- 💻 Exercises solved
- ⏱️ Total study time
- 🔥 Learning streak
- 🏆 Achievements earned

## 🛠️ Advanced Features

### Search for Topics
```bash
./target/release/rust-master search "ownership"
./target/release/rust-master search "traits"
```

### Start from a Specific Chapter
```bash
./target/release/rust-master learn --chapter ch04
```

### List All Content
```bash
# Simple list
./target/release/rust-master list

# Detailed information
./target/release/rust-master list --detailed
```

### Reset Progress
```bash
# With confirmation
./target/release/rust-master reset

# Skip confirmation
./target/release/rust-master reset --yes
```

## 💡 Learning Tips

1. **Start from Chapter 1** - Even if you know programming, Rust has unique concepts
2. **Take Your Time** - Ownership takes time to understand, that's normal!
3. **Practice Regularly** - 30 minutes daily is better than 3 hours once a week
4. **Read Lesson Content** - Each lesson has detailed explanations and examples
5. **Track Your Progress** - Check your progress regularly to stay motivated
6. **Complete Exercises** - Coming soon! Hands-on practice is crucial

## 📁 Where is My Data Stored?

Your progress is automatically saved locally:

- **macOS**: `~/Library/Application Support/com.rustmaster.RustMaster/`
- **Linux**: `~/.local/share/RustMaster/`
- **Windows**: `C:\Users\<username>\AppData\Roaming\rustmaster\RustMaster\`

## 🐛 Troubleshooting

### Build Fails
```bash
# Make sure you have the latest Rust
rustup update

# Clean and rebuild
cargo clean
cargo build --release
```

### Can't Find Lesson Content
Some lessons are still being created. Check the `content/lessons/` directory for available lessons.

### Progress Not Saving
Make sure you have write permissions in your data directory. Check the path using:
```bash
./target/release/rust-master progress
```

## 🎓 Next Steps

1. **Complete Chapter 1-3** - Foundation concepts
2. **Master Chapter 4** - Understanding Ownership (crucial!)
3. **Build Projects** - Chapters 12 and 21 have hands-on projects
4. **Join the Community** - Connect with other Rust learners

## 📖 Additional Resources

- [Official Rust Book](https://doc.rust-lang.org/book/)
- [Rust by Example](https://doc.rust-lang.org/rust-by-example/)
- [Rustlings Exercises](https://github.com/rust-lang/rustlings)
- [Rust Community](https://www.rust-lang.org/community)

## 🤝 Contributing

Want to help improve Rust Master?

1. Add more lesson content to `content/lessons/`
2. Create exercises in `content/exercises/`
3. Design quizzes for `content/quizzes/`
4. Report bugs or suggest features

## 📝 Example Workflow

Here's a typical learning session:

```bash
# 1. Check your progress
./target/release/rust-master progress

# 2. Start interactive mode
./target/release/rust-master

# 3. Select "Browse Chapters"
# 4. Choose a chapter
# 5. Read the lesson
# 6. Mark it complete when done

# Or use CLI directly:
./target/release/rust-master lesson ch01_01
# Read the content
# Answer "yes" when asked to mark complete

# 7. Check updated progress
./target/release/rust-master progress
```

---

**Happy Learning! 🦀**

Remember: Everyone finds Rust challenging at first. The borrow checker is your friend, even if it doesn't feel like it initially. Keep practicing, and it will click!

For questions or feedback, refer to the main [README.md](README.md).
