use anyhow::Result;
use crate::models::UserProgress;
use std::path::PathBuf;

pub struct ProgressManager {
    data_dir: PathBuf,
}

impl ProgressManager {
    pub fn new(data_dir: PathBuf) -> Self {
        Self { data_dir }
    }

    pub fn load(&self) -> Result<UserProgress> {
        // TODO: Implement progress loading
        Ok(UserProgress::new("default".to_string()))
    }

    pub fn save(&self, _progress: &UserProgress) -> Result<()> {
        // TODO: Implement progress saving
        Ok(())
    }
}
