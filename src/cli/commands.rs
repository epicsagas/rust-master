use crate::cli::display::Display;
use crate::core::Curriculum;
use crate::models::UserProgress;
use anyhow::{Context, Result};
use colored::Colorize;
use dialoguer::{theme::ColorfulTheme, Confirm, Select};
use std::fs;
use std::path::PathBuf;

pub struct CommandHandler {
    curriculum: Curriculum,
    progress: UserProgress,
    data_dir: PathBuf,
}

impl CommandHandler {
    pub fn new() -> Result<Self> {
        let data_dir = Self::get_data_dir()?;
        fs::create_dir_all(&data_dir)?;

        let curriculum = Curriculum::load_default()?;
        let progress = Self::load_progress(&data_dir)?;

        Ok(Self {
            curriculum,
            progress,
            data_dir,
        })
    }

    fn get_data_dir() -> Result<PathBuf> {
        let dirs = directories::ProjectDirs::from("com", "rustmaster", "RustMaster")
            .context("Failed to determine data directory")?;
        Ok(dirs.data_dir().to_path_buf())
    }

    fn load_progress(data_dir: &PathBuf) -> Result<UserProgress> {
        let progress_file = data_dir.join("progress.json");

        if progress_file.exists() {
            let data = fs::read_to_string(&progress_file)?;
            let progress: UserProgress = serde_json::from_str(&data)?;
            Ok(progress)
        } else {
            Ok(UserProgress::new("default_user".to_string()))
        }
    }

    fn save_progress(&self) -> Result<()> {
        let progress_file = self.data_dir.join("progress.json");
        let data = serde_json::to_string_pretty(&self.progress)?;
        fs::write(progress_file, data)?;
        Ok(())
    }

    pub fn list_chapters(&self, detailed: bool) -> Result<()> {
        Display::chapter_list(&self.curriculum.chapters);

        if detailed {
            println!("\n{}", "📊 Statistics:".blue().bold());
            println!("  Total Chapters: {}", self.curriculum.chapters.len());
            println!("  Total Lessons: {}", self.curriculum.total_lessons());
        }

        Ok(())
    }

    pub fn view_lesson(&self, lesson_id: &str) -> Result<()> {
        let lesson = self
            .curriculum
            .get_lesson(lesson_id)
            .context("Lesson not found")?;

        let chapter = self
            .curriculum
            .get_chapter(&lesson.chapter_id)
            .context("Chapter not found")?;

        Display::lesson_details(lesson, &chapter.title);

        // Check if content file exists
        let content_path = PathBuf::from(&lesson.content_path);
        if content_path.exists() {
            println!("\n{}", "📖 Lesson Content:".green().bold());
            let content = fs::read_to_string(&content_path)?;
            println!("\n{}", content);
        } else {
            Display::info(&format!(
                "Lesson content will be available at: {}",
                lesson.content_path
            ));
        }

        // Ask if user wants to mark as complete
        let mark_complete = Confirm::with_theme(&ColorfulTheme::default())
            .with_prompt("Mark this lesson as complete?")
            .default(false)
            .interact()?;

        if mark_complete {
            self.mark_lesson_complete(lesson_id)?;
            Display::success("Lesson marked as complete!");
        }

        Ok(())
    }

    pub fn show_progress(&self, detailed: bool) -> Result<()> {
        let total_lessons = self.curriculum.total_lessons();
        let completed_lessons = self
            .progress
            .lessons_completed
            .values()
            .filter(|p| p.completed)
            .count();

        let total_exercises = self.progress.exercises_completed.len();
        let completed_exercises = self
            .progress
            .exercises_completed
            .values()
            .filter(|p| p.completed)
            .count();

        Display::progress_summary(
            total_lessons,
            completed_lessons,
            total_exercises,
            completed_exercises,
            self.progress.total_study_time_minutes,
            self.progress.streak_days,
        );

        if detailed {
            println!("\n{}", "🏆 Achievements:".yellow().bold());
            if self.progress.achievements.is_empty() {
                println!("  No achievements yet. Keep learning!");
            } else {
                for achievement in &self.progress.achievements {
                    println!("  {} {} - {}",
                        achievement.icon,
                        achievement.name.green(),
                        achievement.description
                    );
                }
            }
        }

        Ok(())
    }

    pub fn interactive_learning(&mut self) -> Result<()> {
        Display::welcome();

        loop {
            println!("\n{}", "🎓 Main Menu".cyan().bold());
            Display::menu_option(1, "Browse Chapters", "View all available chapters");
            Display::menu_option(2, "Continue Learning", "Resume from where you left off");
            Display::menu_option(3, "Practice Exercises", "Work on coding exercises");
            Display::menu_option(4, "Take a Quiz", "Test your knowledge");
            Display::menu_option(5, "View Progress", "See your learning statistics");
            Display::menu_option(6, "Search Topics", "Find specific lessons");
            Display::menu_option(0, "Exit", "Quit the program");

            let selection = Select::with_theme(&ColorfulTheme::default())
                .with_prompt("Choose an option")
                .default(0)
                .items(&["Browse Chapters", "Continue Learning", "Practice Exercises", "Take a Quiz", "View Progress", "Search Topics", "Exit"])
                .interact()?;

            match selection {
                0 => self.browse_chapters()?,
                1 => self.continue_learning()?,
                2 => Display::info("Exercise system coming soon!"),
                3 => Display::info("Quiz system coming soon!"),
                4 => self.show_progress(true)?,
                5 => Display::info("Search feature coming soon!"),
                6 => {
                    Display::info("Thank you for learning Rust!");
                    break;
                }
                _ => {}
            }
        }

        Ok(())
    }

    fn browse_chapters(&self) -> Result<()> {
        Display::chapter_list(&self.curriculum.chapters);

        let chapter_titles: Vec<String> = self
            .curriculum
            .chapters
            .iter()
            .map(|c| format!("{} - {}", c.id, c.title))
            .collect();

        let selection = Select::with_theme(&ColorfulTheme::default())
            .with_prompt("Select a chapter to explore")
            .items(&chapter_titles)
            .interact_opt()?;

        if let Some(idx) = selection {
            self.explore_chapter(idx)?;
        }

        Ok(())
    }

    fn explore_chapter(&self, chapter_idx: usize) -> Result<()> {
        let chapter = &self.curriculum.chapters[chapter_idx];

        if chapter.lessons.is_empty() {
            Display::info("This chapter doesn't have lessons yet. Content coming soon!");
            return Ok(());
        }

        let lesson_titles: Vec<String> = chapter
            .lessons
            .iter()
            .map(|l| format!("{} - {} ({})", l.id, l.title, l.difficulty))
            .collect();

        let selection = Select::with_theme(&ColorfulTheme::default())
            .with_prompt("Select a lesson")
            .items(&lesson_titles)
            .interact_opt()?;

        if let Some(idx) = selection {
            let lesson = &chapter.lessons[idx];
            self.view_lesson(&lesson.id)?;
        }

        Ok(())
    }

    fn continue_learning(&mut self) -> Result<()> {
        // Find the first incomplete lesson
        for chapter in &self.curriculum.chapters {
            for lesson in &chapter.lessons {
                if !self.progress.lessons_completed.contains_key(&lesson.id) {
                    Display::info(&format!("Resuming with: {}", lesson.title));
                    return self.view_lesson(&lesson.id);
                }
            }
        }

        Display::success("Congratulations! You've completed all available lessons!");
        Ok(())
    }

    fn mark_lesson_complete(&self, lesson_id: &str) -> Result<()> {
        let mut progress = self.progress.clone();
        progress.mark_lesson_complete(lesson_id.to_string(), 30); // Estimate 30 minutes

        let progress_file = self.data_dir.join("progress.json");
        let data = serde_json::to_string_pretty(&progress)?;
        fs::write(progress_file, data)?;

        Ok(())
    }

    pub fn reset_progress(&mut self, skip_confirmation: bool) -> Result<()> {
        let should_reset = if skip_confirmation {
            true
        } else {
            Confirm::with_theme(&ColorfulTheme::default())
                .with_prompt("Are you sure you want to reset all progress? This cannot be undone!")
                .default(false)
                .interact()?
        };

        if should_reset {
            self.progress = UserProgress::new("default_user".to_string());
            self.save_progress()?;
            Display::success("Progress has been reset!");
        } else {
            Display::info("Reset cancelled.");
        }

        Ok(())
    }
}
