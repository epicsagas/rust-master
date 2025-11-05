use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Exercise {
    pub id: String,
    pub lesson_id: String,
    pub title: String,
    pub description: String,
    pub exercise_type: ExerciseType,
    pub difficulty: super::lesson::Difficulty,
    pub starter_code: Option<String>,
    pub solution_code: Option<String>,
    pub test_cases: Vec<TestCase>,
    pub hints: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ExerciseType {
    Coding,
    FixTheBug,
    FillInTheBlanks,
    RefactorCode,
    ImplementTrait,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestCase {
    pub name: String,
    pub input: String,
    pub expected_output: String,
    pub is_hidden: bool,
}

impl Exercise {
    pub fn new(
        id: String,
        lesson_id: String,
        title: String,
        description: String,
        exercise_type: ExerciseType,
        difficulty: super::lesson::Difficulty,
    ) -> Self {
        Self {
            id,
            lesson_id,
            title,
            description,
            exercise_type,
            difficulty,
            starter_code: None,
            solution_code: None,
            test_cases: Vec::new(),
            hints: Vec::new(),
        }
    }

    pub fn with_starter_code(mut self, code: String) -> Self {
        self.starter_code = Some(code);
        self
    }

    pub fn with_solution(mut self, code: String) -> Self {
        self.solution_code = Some(code);
        self
    }

    pub fn add_test_case(&mut self, test_case: TestCase) {
        self.test_cases.push(test_case);
    }

    pub fn add_hint(&mut self, hint: String) {
        self.hints.push(hint);
    }
}

impl std::fmt::Display for ExerciseType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ExerciseType::Coding => write!(f, "💻 Coding"),
            ExerciseType::FixTheBug => write!(f, "🐛 Fix the Bug"),
            ExerciseType::FillInTheBlanks => write!(f, "✏️  Fill in the Blanks"),
            ExerciseType::RefactorCode => write!(f, "♻️  Refactor Code"),
            ExerciseType::ImplementTrait => write!(f, "🔧 Implement Trait"),
        }
    }
}
