use thiserror::Error;

#[derive(Debug, Error)]
pub enum ForgeError {
    #[error("Invalid workspace root: {0}")]
    InvalidRoot(String),

    #[error("Path escapes workspace boundary: {0}")]
    BoundaryViolation(String),

    #[error("Operation cancelled by user")]
    Cancelled,

    #[error("Workspace changed since scan; refresh required before exporting: {0}")]
    StaleSnapshot(String),

    #[error("File already exists and overwrite was not confirmed: {0}")]
    FileExists(String),

    #[error("Git repository not detected or git unavailable: {0}")]
    GitUnavailable(String),

    #[error("IO error at {path}: {source}")]
    Io {
        path: String,
        #[source]
        source: std::io::Error,
    },

    #[error("Serialization error: {0}")]
    Serialization(String),

    #[error("Configuration error: {0}")]
    Config(String),
}

pub type ForgeResult<T> = Result<T, ForgeError>;

impl ForgeError {
    pub fn io(path: impl Into<String>, source: std::io::Error) -> Self {
        Self::Io {
            path: path.into(),
            source,
        }
    }
}
