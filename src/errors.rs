use std::path::PathBuf;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum XlError {
    #[error("validation failed: {0}")]
    Validation(String),

    #[error("I/O error for {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    #[error("failed to parse workbook {path}: {message}")]
    ExcelParse { path: PathBuf, message: String },

    #[error("sheet not found: {0}")]
    SheetNotFound(String),

    #[error("failed to write {path}: {source}")]
    Write {
        path: PathBuf,
        #[source]
        source: anyhow::Error,
    },

    #[error("configuration error: {0}")]
    Config(String),
}

pub type Result<T> = std::result::Result<T, XlError>;

#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExitCode {
    Success = 0,
    Usage = 2,
    Io = 3,
    Parse = 4,
    Write = 5,
}

impl From<&XlError> for ExitCode {
    fn from(value: &XlError) -> Self {
        match value {
            XlError::Validation(_) | XlError::Config(_) | XlError::SheetNotFound(_) => Self::Usage,
            XlError::Io { .. } => Self::Io,
            XlError::ExcelParse { .. } => Self::Parse,
            XlError::Write { .. } => Self::Write,
        }
    }
}

pub fn io_error(path: impl Into<PathBuf>, source: std::io::Error) -> XlError {
    XlError::Io {
        path: path.into(),
        source,
    }
}
