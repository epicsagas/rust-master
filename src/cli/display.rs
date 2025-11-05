use crate::models::{Lesson, LessonChapter};
use colored::*;
use comfy_table::{presets::UTF8_FULL, Cell, Color, ContentArrangement, Table};

pub struct Display;

impl Display {
    pub fn welcome() {
        println!("\n{}", "╔════════════════════════════════════════════════╗".cyan().bold());
        println!("{}", "║      🦀 RUST MASTER LEARNING SYSTEM 🦀       ║".cyan().bold());
        println!("{}", "╚════════════════════════════════════════════════╝".cyan().bold());
        println!("\n{}\n", "Master Rust through the official Rust Book with interactive learning!".white());
    }

    pub fn chapter_list(chapters: &[LessonChapter]) {
        let mut table = Table::new();
        table
            .load_preset(UTF8_FULL)
            .set_content_arrangement(ContentArrangement::Dynamic)
            .set_header(vec![
                Cell::new("ID").fg(Color::Cyan),
                Cell::new("Chapter").fg(Color::Cyan),
                Cell::new("Lessons").fg(Color::Cyan),
                Cell::new("Description").fg(Color::Cyan),
            ]);

        for chapter in chapters {
            table.add_row(vec![
                Cell::new(&chapter.id).fg(Color::Yellow),
                Cell::new(&chapter.title).fg(Color::Green),
                Cell::new(chapter.lessons.len()).fg(Color::White),
                Cell::new(&chapter.description).fg(Color::White),
            ]);
        }

        println!("\n{}", table);
    }

    pub fn lesson_details(lesson: &Lesson, chapter_title: &str) {
        println!("\n{}", "═".repeat(60).cyan());
        println!("{} {}", "📖 Chapter:".cyan().bold(), chapter_title.white().bold());
        println!("{} {}", "📝 Lesson:".cyan().bold(), lesson.title.white().bold());
        println!("{}", "═".repeat(60).cyan());

        println!("\n{} {}", "⏱️  Duration:".yellow(), format!("{} minutes", lesson.duration_minutes).white());
        println!("{} {}", "📊 Difficulty:".yellow(), lesson.difficulty);

        if !lesson.key_concepts.is_empty() {
            println!("\n{}", "🎯 Key Concepts:".green().bold());
            for concept in &lesson.key_concepts {
                println!("  • {}", concept.white());
            }
        }

        if !lesson.prerequisites.is_empty() {
            println!("\n{}", "⚠️  Prerequisites:".red().bold());
            for prereq in &lesson.prerequisites {
                println!("  • {}", prereq.white());
            }
        }

        println!("\n{}", "─".repeat(60).cyan());
    }

    pub fn progress_summary(
        total_lessons: usize,
        completed_lessons: usize,
        total_exercises: usize,
        completed_exercises: usize,
        study_time: u64,
        streak: u32,
    ) {
        println!("\n{}", "╔════════════════════════════════════════════════╗".cyan().bold());
        println!("{}", "║              📊 YOUR PROGRESS 📊              ║".cyan().bold());
        println!("{}", "╚════════════════════════════════════════════════╝".cyan().bold());

        let lesson_percentage = if total_lessons > 0 {
            (completed_lessons as f32 / total_lessons as f32) * 100.0
        } else {
            0.0
        };

        let exercise_percentage = if total_exercises > 0 {
            (completed_exercises as f32 / total_exercises as f32) * 100.0
        } else {
            0.0
        };

        println!("\n{} {}/{} ({:.1}%)",
            "📚 Lessons Completed:".green().bold(),
            completed_lessons.to_string().yellow(),
            total_lessons.to_string().white(),
            lesson_percentage
        );

        println!("{} {}/{} ({:.1}%)",
            "💻 Exercises Completed:".green().bold(),
            completed_exercises.to_string().yellow(),
            total_exercises.to_string().white(),
            exercise_percentage
        );

        println!("{} {} hours",
            "⏱️  Total Study Time:".green().bold(),
            (study_time as f32 / 60.0).to_string().yellow()
        );

        println!("{} {} days 🔥",
            "📅 Current Streak:".green().bold(),
            streak.to_string().yellow()
        );

        Self::progress_bar(lesson_percentage);
        println!();
    }

    pub fn progress_bar(percentage: f32) {
        let bar_length = 40;
        let filled = ((percentage / 100.0) * bar_length as f32) as usize;
        let empty = bar_length - filled;

        print!("\n  [");
        print!("{}", "█".repeat(filled).green());
        print!("{}", "░".repeat(empty).white());
        print!("] {:.1}%\n", percentage);
    }

    pub fn success(message: &str) {
        println!("\n{} {}", "✅".green(), message.green());
    }

    pub fn error(message: &str) {
        println!("\n{} {}", "❌".red(), message.red());
    }

    pub fn info(message: &str) {
        println!("\n{} {}", "ℹ️".cyan(), message.cyan());
    }

    pub fn warning(message: &str) {
        println!("\n{} {}", "⚠️".yellow(), message.yellow());
    }

    pub fn separator() {
        println!("\n{}\n", "─".repeat(60).cyan());
    }

    pub fn menu_option(number: usize, text: &str, description: &str) {
        println!("  {} {} - {}",
            format!("[{}]", number).cyan().bold(),
            text.white().bold(),
            description.white()
        );
    }
}
