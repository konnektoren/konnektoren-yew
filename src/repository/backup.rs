use serde::{Deserialize, Serialize};

pub const BACKUP_KEY: &str = "konnektoren_backup";

#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum BackupError {
    #[error("Failed to access backup service: {0}")]
    AccessError(String),

    #[error("Backup not found: {0}")]
    NotFound(String),

    #[error("Unknown error occurred: {0}")]
    Unknown(String),
}

pub trait Backup<T: Serialize + for<'de> Deserialize<'de>> {
    fn list_backups(&self) -> impl Future<Output = Result<Vec<BackupInfo>, BackupError>>;
    fn backup(&self, id: &str, value: &T) -> impl Future<Output = Result<BackupInfo, BackupError>>;
    fn restore(&self, id: &str) -> impl Future<Output = Result<T, BackupError>>;
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BackupInfo {
    pub id: String,
    pub name: String,
    pub created_at: String,
}
