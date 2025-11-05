use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserProgress {
    pub user_id: String,
    pub created_at: DateTime<Utc>,
    pub last_updated: DateTime<Utc>,
    pub lessons_completed: HashMap<String, LessonProgress>,
    pub exercises_completed: HashMap<String, ExerciseProgress>,
    pub quizzes_completed: HashMap<String, QuizProgress>,
    pub total_study_time_minutes: u64,
    pub streak_days: u32,
    pub achievements: Vec<Achievement>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LessonProgress {
    pub lesson_id: String,
    pub completed: bool,
    pub completed_at: Option<DateTime<Utc>>,
    pub time_spent_minutes: u32,
    pub notes: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExerciseProgress {
    pub exercise_id: String,
    pub completed: bool,
    pub attempts: u32,
    pub passed_tests: u32,
    pub total_tests: u32,
    pub completed_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuizProgress {
    pub quiz_id: String,
    pub completed: bool,
    pub score: f32,
    pub attempts: u32,
    pub completed_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Achievement {
    pub id: String,
    pub name: String,
    pub description: String,
    pub earned_at: DateTime<Utc>,
    pub icon: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Progress {
    pub current_chapter: usize,
    pub current_lesson: usize,
    pub completion_percentage: f32,
}

impl UserProgress {
    pub fn new(user_id: String) -> Self {
        let now = Utc::now();
        Self {
            user_id,
            created_at: now,
            last_updated: now,
            lessons_completed: HashMap::new(),
            exercises_completed: HashMap::new(),
            quizzes_completed: HashMap::new(),
            total_study_time_minutes: 0,
            streak_days: 0,
            achievements: Vec::new(),
        }
    }

    pub fn mark_lesson_complete(&mut self, lesson_id: String, time_spent: u32) {
        let progress = LessonProgress {
            lesson_id: lesson_id.clone(),
            completed: true,
            completed_at: Some(Utc::now()),
            time_spent_minutes: time_spent,
            notes: String::new(),
        };
        self.lessons_completed.insert(lesson_id, progress);
        self.total_study_time_minutes += time_spent as u64;
        self.last_updated = Utc::now();
    }

    pub fn mark_exercise_complete(
        &mut self,
        exercise_id: String,
        passed_tests: u32,
        total_tests: u32,
    ) {
        let progress = self
            .exercises_completed
            .entry(exercise_id.clone())
            .or_insert(ExerciseProgress {
                exercise_id: exercise_id.clone(),
                completed: false,
                attempts: 0,
                passed_tests: 0,
                total_tests,
                completed_at: None,
            });

        progress.attempts += 1;
        progress.passed_tests = passed_tests;

        if passed_tests == total_tests {
            progress.completed = true;
            progress.completed_at = Some(Utc::now());
        }

        self.last_updated = Utc::now();
    }

    pub fn mark_quiz_complete(&mut self, quiz_id: String, score: f32) {
        let progress = self
            .quizzes_completed
            .entry(quiz_id.clone())
            .or_insert(QuizProgress {
                quiz_id: quiz_id.clone(),
                completed: false,
                score: 0.0,
                attempts: 0,
                completed_at: None,
            });

        progress.attempts += 1;
        progress.score = score.max(progress.score);

        if score >= 70.0 {
            progress.completed = true;
            progress.completed_at = Some(Utc::now());
        }

        self.last_updated = Utc::now();
    }

    pub fn add_achievement(&mut self, achievement: Achievement) {
        if !self.achievements.iter().any(|a| a.id == achievement.id) {
            self.achievements.push(achievement);
        }
    }

    pub fn overall_progress(&self) -> f32 {
        let total_items = self.lessons_completed.len()
            + self.exercises_completed.len()
            + self.quizzes_completed.len();
        let completed_items = self
            .lessons_completed
            .values()
            .filter(|p| p.completed)
            .count()
            + self
                .exercises_completed
                .values()
                .filter(|p| p.completed)
                .count()
            + self
                .quizzes_completed
                .values()
                .filter(|p| p.completed)
                .count();

        if total_items == 0 {
            0.0
        } else {
            (completed_items as f32 / total_items as f32) * 100.0
        }
    }
}
