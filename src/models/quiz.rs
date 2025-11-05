use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Quiz {
    pub id: String,
    pub lesson_id: String,
    pub title: String,
    pub description: String,
    pub questions: Vec<Question>,
    pub pass_percentage: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Question {
    pub id: String,
    pub question_text: String,
    pub question_type: QuestionType,
    pub points: u32,
    pub explanation: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum QuestionType {
    MultipleChoice {
        options: Vec<String>,
        correct_answer: usize,
    },
    MultipleSelect {
        options: Vec<String>,
        correct_answers: Vec<usize>,
    },
    TrueFalse {
        correct_answer: bool,
    },
    CodeOutput {
        code: String,
        correct_output: String,
    },
}

impl Quiz {
    pub fn new(id: String, lesson_id: String, title: String, pass_percentage: f32) -> Self {
        Self {
            id,
            lesson_id,
            title,
            description: String::new(),
            questions: Vec::new(),
            pass_percentage,
        }
    }

    pub fn add_question(&mut self, question: Question) {
        self.questions.push(question);
    }

    pub fn total_points(&self) -> u32 {
        self.questions.iter().map(|q| q.points).sum()
    }
}

impl Question {
    pub fn new(
        id: String,
        question_text: String,
        question_type: QuestionType,
        points: u32,
        explanation: String,
    ) -> Self {
        Self {
            id,
            question_text,
            question_type,
            points,
            explanation,
        }
    }

    pub fn check_answer(&self, user_answer: &str) -> bool {
        match &self.question_type {
            QuestionType::MultipleChoice { correct_answer, .. } => {
                user_answer.parse::<usize>().ok() == Some(*correct_answer)
            }
            QuestionType::TrueFalse { correct_answer } => {
                user_answer.to_lowercase() == correct_answer.to_string().to_lowercase()
            }
            QuestionType::CodeOutput { correct_output, .. } => {
                user_answer.trim() == correct_output.trim()
            }
            QuestionType::MultipleSelect { correct_answers, .. } => {
                let user_selections: Vec<usize> = user_answer
                    .split(',')
                    .filter_map(|s| s.trim().parse().ok())
                    .collect();
                user_selections == *correct_answers
            }
        }
    }
}
