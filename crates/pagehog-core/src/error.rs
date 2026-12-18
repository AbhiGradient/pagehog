use std::path::PathBuf;

use serde::{Deserialize, Serialize};

pub type Result<T> = std::result::Result<T, AppError>;

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("file operation failed: {0}")]
    Io(#[from] std::io::Error),
    #[error("not a readable PDF: {0}")]
    InvalidPdf(String),
    #[error("this document is password protected")]
    PasswordRequired,
    #[error("the password is incorrect")]
    IncorrectPassword,
    #[error("not supported: {0}")]
    Unsupported(String),
    #[error("local storage failure: {0}")]
    Storage(String),
    #[error("an output file already exists: {}", .0.display())]
    OutputExists(PathBuf),
    #[error("refusing to overwrite a source document: {}", .0.display())]
    SourceOverwriteRefused(PathBuf),
    #[error("the output failed verification: {0}")]
    VerificationFailed(String),
    #[error("the operation was cancelled")]
    Cancelled,
    #[error("not found: {0}")]
    NotFound(String),
    #[error("invalid input: {0}")]
    InvalidInput(String),
    #[error("the document has unsaved changes")]
    UnsavedChanges,
    #[error("nothing to {0}")]
    NothingTo(&'static str),
    #[error("internal error: {0}")]
    Internal(String),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ErrorDto {
    pub code: String,
    pub message: String,
}

impl AppError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::Io(_) => "io",
            Self::InvalidPdf(_) => "invalid_pdf",
            Self::PasswordRequired => "password_required",
            Self::IncorrectPassword => "incorrect_password",
            Self::Unsupported(_) => "unsupported",
            Self::Storage(_) => "storage",
            Self::OutputExists(_) => "output_exists",
            Self::SourceOverwriteRefused(_) => "source_overwrite_refused",
            Self::VerificationFailed(_) => "verification_failed",
            Self::Cancelled => "cancelled",
            Self::NotFound(_) => "not_found",
            Self::InvalidInput(_) => "invalid_input",
            Self::UnsavedChanges => "unsaved_changes",
            Self::NothingTo(_) => "nothing_to_do",
            Self::Internal(_) => "internal",
        }
    }

    pub fn to_dto(&self) -> ErrorDto {
        ErrorDto {
            code: self.code().to_string(),
            message: self.to_string(),
        }
    }
}

impl From<rusqlite::Error> for AppError {
    fn from(error: rusqlite::Error) -> Self {
        Self::Storage(error.to_string())
    }
}

impl From<&AppError> for ErrorDto {
    fn from(error: &AppError) -> Self {
        error.to_dto()
    }
}
