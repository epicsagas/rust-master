use crate::models::lesson::{Difficulty, Lesson, LessonChapter};
use anyhow::Result;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Curriculum {
    pub chapters: Vec<LessonChapter>,
}

impl Curriculum {
    pub fn load_default() -> Result<Self> {
        let chapters = Self::create_rust_book_curriculum();
        Ok(Self { chapters })
    }

    fn create_rust_book_curriculum() -> Vec<LessonChapter> {
        vec![
            Self::chapter_1_getting_started(),
            Self::chapter_2_guessing_game(),
            Self::chapter_3_common_concepts(),
            Self::chapter_4_ownership(),
            Self::chapter_5_structs(),
            Self::chapter_6_enums(),
            Self::chapter_7_packages_crates_modules(),
            Self::chapter_8_collections(),
            Self::chapter_9_error_handling(),
            Self::chapter_10_generics_traits_lifetimes(),
            Self::chapter_11_testing(),
            Self::chapter_12_io_project(),
            Self::chapter_13_functional_features(),
            Self::chapter_14_cargo_crates(),
            Self::chapter_15_smart_pointers(),
            Self::chapter_16_concurrency(),
            Self::chapter_17_async(),
            Self::chapter_18_oop_features(),
            Self::chapter_19_patterns(),
            Self::chapter_20_advanced_features(),
            Self::chapter_21_final_project(),
        ]
    }

    fn chapter_1_getting_started() -> LessonChapter {
        let mut chapter = LessonChapter::new(
            "ch01".to_string(),
            "Getting Started".to_string(),
            "Install Rust and write your first program".to_string(),
            1,
        );

        chapter.add_lesson(Lesson::new(
            "ch01_01".to_string(),
            "ch01".to_string(),
            "Installation".to_string(),
            "content/lessons/ch01_01_installation.md".to_string(),
            15,
            Difficulty::Beginner,
            1,
        ).with_key_concepts(vec![
            "rustup".to_string(),
            "cargo".to_string(),
            "rustc".to_string(),
        ]));

        chapter.add_lesson(Lesson::new(
            "ch01_02".to_string(),
            "ch01".to_string(),
            "Hello, World!".to_string(),
            "content/lessons/ch01_02_hello_world.md".to_string(),
            20,
            Difficulty::Beginner,
            2,
        ).with_key_concepts(vec![
            "main function".to_string(),
            "println! macro".to_string(),
            "compilation".to_string(),
        ]));

        chapter.add_lesson(Lesson::new(
            "ch01_03".to_string(),
            "ch01".to_string(),
            "Hello, Cargo!".to_string(),
            "content/lessons/ch01_03_hello_cargo.md".to_string(),
            25,
            Difficulty::Beginner,
            3,
        ).with_key_concepts(vec![
            "cargo new".to_string(),
            "cargo build".to_string(),
            "cargo run".to_string(),
            "Cargo.toml".to_string(),
        ]));

        chapter
    }

    fn chapter_2_guessing_game() -> LessonChapter {
        let mut chapter = LessonChapter::new(
            "ch02".to_string(),
            "Programming a Guessing Game".to_string(),
            "Learn Rust basics by building a number guessing game".to_string(),
            2,
        );

        chapter.add_lesson(Lesson::new(
            "ch02_01".to_string(),
            "ch02".to_string(),
            "Setting Up the Guessing Game".to_string(),
            "content/lessons/ch02_01_guessing_game.md".to_string(),
            45,
            Difficulty::Beginner,
            1,
        ).with_key_concepts(vec![
            "std::io".to_string(),
            "variables".to_string(),
            "String::new()".to_string(),
            "read_line".to_string(),
            "expect".to_string(),
        ]));

        chapter
    }

    fn chapter_3_common_concepts() -> LessonChapter {
        let mut chapter = LessonChapter::new(
            "ch03".to_string(),
            "Common Programming Concepts".to_string(),
            "Variables, data types, functions, and control flow".to_string(),
            3,
        );

        chapter.add_lesson(Lesson::new(
            "ch03_01".to_string(),
            "ch03".to_string(),
            "Variables and Mutability".to_string(),
            "content/lessons/ch03_01_variables.md".to_string(),
            30,
            Difficulty::Beginner,
            1,
        ).with_key_concepts(vec![
            "let".to_string(),
            "mut".to_string(),
            "constants".to_string(),
            "shadowing".to_string(),
        ]));

        chapter.add_lesson(Lesson::new(
            "ch03_02".to_string(),
            "ch03".to_string(),
            "Data Types".to_string(),
            "content/lessons/ch03_02_data_types.md".to_string(),
            35,
            Difficulty::Beginner,
            2,
        ).with_key_concepts(vec![
            "scalar types".to_string(),
            "compound types".to_string(),
            "type annotations".to_string(),
        ]));

        chapter.add_lesson(Lesson::new(
            "ch03_03".to_string(),
            "ch03".to_string(),
            "Functions".to_string(),
            "content/lessons/ch03_03_functions.md".to_string(),
            30,
            Difficulty::Beginner,
            3,
        ).with_key_concepts(vec![
            "fn keyword".to_string(),
            "parameters".to_string(),
            "return values".to_string(),
            "expressions vs statements".to_string(),
        ]));

        chapter.add_lesson(Lesson::new(
            "ch03_04".to_string(),
            "ch03".to_string(),
            "Control Flow".to_string(),
            "content/lessons/ch03_04_control_flow.md".to_string(),
            30,
            Difficulty::Beginner,
            4,
        ).with_key_concepts(vec![
            "if expressions".to_string(),
            "loop".to_string(),
            "while".to_string(),
            "for".to_string(),
        ]));

        chapter
    }

    fn chapter_4_ownership() -> LessonChapter {
        let mut chapter = LessonChapter::new(
            "ch04".to_string(),
            "Understanding Ownership".to_string(),
            "Rust's unique feature for memory safety without garbage collection".to_string(),
            4,
        );

        chapter.add_lesson(Lesson::new(
            "ch04_01".to_string(),
            "ch04".to_string(),
            "What is Ownership?".to_string(),
            "content/lessons/ch04_01_ownership.md".to_string(),
            40,
            Difficulty::Intermediate,
            1,
        ).with_key_concepts(vec![
            "ownership rules".to_string(),
            "stack vs heap".to_string(),
            "move semantics".to_string(),
            "drop".to_string(),
        ]));

        chapter.add_lesson(Lesson::new(
            "ch04_02".to_string(),
            "ch04".to_string(),
            "References and Borrowing".to_string(),
            "content/lessons/ch04_02_references.md".to_string(),
            45,
            Difficulty::Intermediate,
            2,
        ).with_key_concepts(vec![
            "references".to_string(),
            "borrowing".to_string(),
            "mutable references".to_string(),
            "dangling references".to_string(),
        ]));

        chapter.add_lesson(Lesson::new(
            "ch04_03".to_string(),
            "ch04".to_string(),
            "The Slice Type".to_string(),
            "content/lessons/ch04_03_slices.md".to_string(),
            35,
            Difficulty::Intermediate,
            3,
        ).with_key_concepts(vec![
            "string slices".to_string(),
            "array slices".to_string(),
            "&str vs String".to_string(),
        ]));

        chapter
    }

    fn chapter_5_structs() -> LessonChapter {
        let mut chapter = LessonChapter::new(
            "ch05".to_string(),
            "Using Structs".to_string(),
            "Define and use custom data types with structs".to_string(),
            5,
        );

        chapter.add_lesson(Lesson::new(
            "ch05_01".to_string(),
            "ch05".to_string(),
            "Defining and Instantiating Structs".to_string(),
            "content/lessons/ch05_01_structs.md".to_string(),
            35,
            Difficulty::Beginner,
            1,
        ).with_key_concepts(vec![
            "struct definition".to_string(),
            "field init shorthand".to_string(),
            "struct update syntax".to_string(),
        ]));

        chapter.add_lesson(Lesson::new(
            "ch05_02".to_string(),
            "ch05".to_string(),
            "Method Syntax".to_string(),
            "content/lessons/ch05_02_methods.md".to_string(),
            40,
            Difficulty::Intermediate,
            2,
        ).with_key_concepts(vec![
            "impl blocks".to_string(),
            "&self".to_string(),
            "associated functions".to_string(),
        ]));

        chapter
    }

    // Stub implementations for remaining chapters
    fn chapter_6_enums() -> LessonChapter {
        LessonChapter::new(
            "ch06".to_string(),
            "Enums and Pattern Matching".to_string(),
            "Define enums and use pattern matching".to_string(),
            6,
        )
    }

    fn chapter_7_packages_crates_modules() -> LessonChapter {
        LessonChapter::new(
            "ch07".to_string(),
            "Managing Growing Projects".to_string(),
            "Packages, crates, and modules".to_string(),
            7,
        )
    }

    fn chapter_8_collections() -> LessonChapter {
        LessonChapter::new(
            "ch08".to_string(),
            "Common Collections".to_string(),
            "Vectors, strings, and hash maps".to_string(),
            8,
        )
    }

    fn chapter_9_error_handling() -> LessonChapter {
        LessonChapter::new(
            "ch09".to_string(),
            "Error Handling".to_string(),
            "Recoverable and unrecoverable errors".to_string(),
            9,
        )
    }

    fn chapter_10_generics_traits_lifetimes() -> LessonChapter {
        LessonChapter::new(
            "ch10".to_string(),
            "Generic Types, Traits, and Lifetimes".to_string(),
            "Write flexible and reusable code".to_string(),
            10,
        )
    }

    fn chapter_11_testing() -> LessonChapter {
        LessonChapter::new(
            "ch11".to_string(),
            "Writing Automated Tests".to_string(),
            "Testing your Rust programs".to_string(),
            11,
        )
    }

    fn chapter_12_io_project() -> LessonChapter {
        LessonChapter::new(
            "ch12".to_string(),
            "An I/O Project: Building a Command Line Program".to_string(),
            "Build a grep-like tool".to_string(),
            12,
        )
    }

    fn chapter_13_functional_features() -> LessonChapter {
        LessonChapter::new(
            "ch13".to_string(),
            "Functional Language Features".to_string(),
            "Closures and iterators".to_string(),
            13,
        )
    }

    fn chapter_14_cargo_crates() -> LessonChapter {
        LessonChapter::new(
            "ch14".to_string(),
            "More about Cargo and Crates.io".to_string(),
            "Publish your own crates".to_string(),
            14,
        )
    }

    fn chapter_15_smart_pointers() -> LessonChapter {
        LessonChapter::new(
            "ch15".to_string(),
            "Smart Pointers".to_string(),
            "Box, Rc, RefCell, and more".to_string(),
            15,
        )
    }

    fn chapter_16_concurrency() -> LessonChapter {
        LessonChapter::new(
            "ch16".to_string(),
            "Fearless Concurrency".to_string(),
            "Threads, message passing, and shared state".to_string(),
            16,
        )
    }

    fn chapter_17_async() -> LessonChapter {
        LessonChapter::new(
            "ch17".to_string(),
            "Async Await".to_string(),
            "Asynchronous programming in Rust".to_string(),
            17,
        )
    }

    fn chapter_18_oop_features() -> LessonChapter {
        LessonChapter::new(
            "ch18".to_string(),
            "Object-Oriented Programming Features".to_string(),
            "OOP patterns in Rust".to_string(),
            18,
        )
    }

    fn chapter_19_patterns() -> LessonChapter {
        LessonChapter::new(
            "ch19".to_string(),
            "Patterns and Matching".to_string(),
            "Advanced pattern matching".to_string(),
            19,
        )
    }

    fn chapter_20_advanced_features() -> LessonChapter {
        LessonChapter::new(
            "ch20".to_string(),
            "Advanced Features".to_string(),
            "Unsafe Rust, macros, and more".to_string(),
            20,
        )
    }

    fn chapter_21_final_project() -> LessonChapter {
        LessonChapter::new(
            "ch21".to_string(),
            "Final Project: Building a Multithreaded Web Server".to_string(),
            "Apply everything you've learned".to_string(),
            21,
        )
    }

    pub fn get_chapter(&self, chapter_id: &str) -> Option<&LessonChapter> {
        self.chapters.iter().find(|c| c.id == chapter_id)
    }

    pub fn get_lesson(&self, lesson_id: &str) -> Option<&Lesson> {
        self.chapters
            .iter()
            .flat_map(|c| &c.lessons)
            .find(|l| l.id == lesson_id)
    }

    pub fn total_lessons(&self) -> usize {
        self.chapters.iter().map(|c| c.lessons.len()).sum()
    }
}
