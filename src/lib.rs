//! NLKTRS - Natural Language Toolkit for Rust
//! 
//! A comprehensive natural language processing library for Rust, inspired by NLTK.
//! This library provides tools for text processing, tokenization, stemming,
//! part-of-speech tagging, and more.
//! 
//! # Quick Start
//! 
//! ```rust
//! use nlktrs::tokenize::Tokenizer;
//! use nlktrs::stem::Stemmer;
//! 
//! fn main() {
//!     // Tokenize text
//!     let text = "Hello world! This is a test.";
//!     let tokens = Tokenizer::new().tokenize(text);
//!     println!("Tokens: {:?}", tokens);
//!     
//!     // Stem words
//!     let stemmer = Stemmer::new("english").unwrap();
//!     let stemmed: Vec<String> = tokens.iter()
//!         .map(|token| stemmer.stem(token))
//!         .collect();
//!     println!("Stemmed: {:?}", stemmed);
//! }
//! ```

pub mod tokenize;
pub mod stem;
pub mod pos;
pub mod corpus;
pub mod utils;
pub mod error;
pub mod download;
pub mod ner;
pub mod sentiment;

#[cfg(feature = "python")]
pub mod python;
#[cfg(feature = "wasm")]
pub mod wasm;
#[cfg(feature = "wasm")]
pub mod wasm_minimal;

// Re-export commonly used items
pub use error::{NlktrsError, NlktrsResult};
pub use tokenize::Tokenizer;
pub use stem::Stemmer;
pub use pos::POSTagger;
pub use corpus::Corpus;
pub use ner::{NERTagger, EntitySpan, EntityType};
pub use sentiment::{SentimentAnalyzer, SentimentLabel, SentimentResult};

/// Version information
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Initialize the library (sets up logging, downloads resources if needed)
pub async fn init() -> NlktrsResult<()> {
    env_logger::init();
    log::info!("NLKTRS v{} initialized", VERSION);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_version() {
        assert!(!VERSION.is_empty());
    }
}
