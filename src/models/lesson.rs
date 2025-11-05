use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LessonChapter {
    pub id: String,
    pub title: String,
    pub description: String,
    pub lessons: Vec<Lesson>,
    pub order: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Lesson {
    pub id: String,
    pub chapter_id: String,
    pub title: String,
    pub content_path: String,
    pub duration_minutes: u32,
    pub difficulty: Difficulty,
    pub order: usize,
    pub prerequisites: Vec<String>,
    pub key_concepts: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum Difficulty {
    Beginner,
    Intermediate,
    Advanced,
}

impl std::fmt::Display for Difficulty {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Difficulty::Beginner => write!(f, "🟢 Beginner"),
            Difficulty::Intermediate => write!(f, "🟡 Intermediate"),
            Difficulty::Advanced => write!(f, "🔴 Advanced"),
        }
    }
}

impl LessonChapter {
    pub fn new(id: String, title: String, description: String, order: usize) -> Self {
        Self {
            id,
            title,
            description,
            lessons: Vec::new(),
            order,
        }
    }

    pub fn add_lesson(&mut self, lesson: Lesson) {
        self.lessons.push(lesson);
        self.lessons.sort_by_key(|l| l.order);
    }
}

impl Lesson {
    pub fn new(
        id: String,
        chapter_id: String,
        title: String,
        content_path: String,
        duration_minutes: u32,
        difficulty: Difficulty,
        order: usize,
    ) -> Self {
        Self {
            id,
            chapter_id,
            title,
            content_path,
            duration_minutes,
            difficulty,
            order,
            prerequisites: Vec::new(),
            key_concepts: Vec::new(),
        }
    }

    pub fn with_prerequisites(mut self, prerequisites: Vec<String>) -> Self {
        self.prerequisites = prerequisites;
        self
    }

    pub fn with_key_concepts(mut self, key_concepts: Vec<String>) -> Self {
        self.key_concepts = key_concepts;
        self
    }
}
