use anyhow::Result;

pub struct ExerciseRunner;

impl ExerciseRunner {
    pub fn run_tests(_code: &str) -> Result<Vec<TestResult>> {
        // TODO: Implement exercise test runner
        Ok(vec![])
    }
}

pub struct TestResult {
    pub name: String,
    pub passed: bool,
    pub message: String,
}
