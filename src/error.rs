use thiserror::Error;

/// Custom error type for NLKTRS operations
#[derive(Error, Debug)]
pub enum NlktrsError {
    #[error("Tokenization error: {0}")]
    TokenizationError(String),
    
    #[error("Stemming error: {0}")]
    StemmingError(String),
    
    #[error("POS tagging error: {0}")]
    POSTaggingError(String),
    
    #[error("Corpus error: {0}")]
    CorpusError(String),
    
    #[error("Download error: {0}")]
    DownloadError(String),
    
    #[error("Unsupported language: {0}")]
    UnsupportedLanguage(String),
    
    #[error("Invalid input: {0}")]
    InvalidInput(String),
    
    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
    
    #[error("JSON error: {0}")]
    JsonError(#[from] serde_json::Error),
    
    #[cfg(feature = "download-resources")]
    #[error("HTTP error: {0}")]
    HttpError(#[from] reqwest::Error),
    
    #[error("Regex error: {0}")]
    RegexError(#[from] regex::Error),

    #[error("CSV error: {0}")]
    CsvError(#[from] csv::Error),
}

/// Result type for NLKTRS operations
pub type NlktrsResult<T> = Result<T, NlktrsError>;

impl From<String> for NlktrsError {
    fn from(err: String) -> Self {
        NlktrsError::InvalidInput(err)
    }
}

impl From<&str> for NlktrsError {
    fn from(err: &str) -> Self {
        NlktrsError::InvalidInput(err.to_string())
    }
}
