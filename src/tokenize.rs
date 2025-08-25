use regex::Regex;
use unicode_segmentation::UnicodeSegmentation;
use crate::error::{NlktrsError, NlktrsResult};

/// Tokenization strategies
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TokenizationStrategy {
    /// Simple whitespace-based tokenization
    Whitespace,
    /// Word tokenization (handles punctuation)
    Word,
    /// Sentence tokenization
    Sentence,
    /// Custom regex-based tokenization
    Regex,
}

/// Configuration for tokenization
#[derive(Debug, Clone)]
pub struct TokenizerConfig {
    pub strategy: TokenizationStrategy,
    pub preserve_case: bool,
    pub remove_punctuation: bool,
    pub custom_regex: Option<String>,
}

impl Default for TokenizerConfig {
    fn default() -> Self {
        Self {
            strategy: TokenizationStrategy::Word,
            preserve_case: true,
            remove_punctuation: false,
            custom_regex: None,
        }
    }
}

/// Main tokenizer struct
pub struct Tokenizer {
    config: TokenizerConfig,
    word_regex: Regex,
    sentence_regex: Regex,
}

impl Tokenizer {
    /// Create a new tokenizer with default configuration
    pub fn new() -> Self {
        Self::with_config(TokenizerConfig::default())
    }

    /// Create a new tokenizer with custom configuration
    pub fn with_config(config: TokenizerConfig) -> Self {
        let word_regex = Regex::new(r"\b\w+\b").unwrap();
        let sentence_regex = Regex::new(r"[.!?]+").unwrap();
        
        Self {
            config,
            word_regex,
            sentence_regex,
        }
    }

    /// Tokenize text into words
    pub fn tokenize(&self, text: &str) -> Vec<String> {
        match self.config.strategy {
            TokenizationStrategy::Whitespace => self.tokenize_whitespace(text),
            TokenizationStrategy::Word => self.tokenize_words(text),
            TokenizationStrategy::Sentence => self.tokenize_sentences(text),
            TokenizationStrategy::Regex => self.tokenize_regex(text),
        }
    }

    /// Tokenize by whitespace
    fn tokenize_whitespace(&self, text: &str) -> Vec<String> {
        text.split_whitespace()
            .map(|s| self.apply_casing(s.to_string()))
            .collect()
    }

    /// Preserve hashtags/mentions as a single token starting with '#' or '@'
    fn read_tag_token(chars: &[char], start: usize) -> (String, usize) {
        let mut i = start;
        let mut buf = String::new();
        buf.push(chars[i]);
        i += 1;
        while i < chars.len() {
            let c = chars[i];
            if c.is_alphanumeric() || c == '_' { buf.push(c); i += 1; } else { break; }
        }
        (buf, i)
    }

    /// Split common English contractions into two tokens
    fn split_contraction(token: &str) -> Option<(String, String)> {
        let lower = token.to_lowercase();
        // Special-case: split "don't" → ["don", "'t"] instead of ["do", "n't"]
        if lower.ends_with("n't") && token.len() > 3 {
            let split_at = token.len() - 2; // keep "n" with the base
            let (base, tail) = token.split_at(split_at);
            return Some((base.to_string(), tail.to_string()));
        }
        let suffixes = ["'re", "'ve", "'ll", "'d", "'s", "'m"];
        for suf in suffixes.iter() {
            if lower.ends_with(suf) && token.len() > suf.len() {
                let split_at = token.len() - suf.len();
                let (base, tail) = token.split_at(split_at);
                return Some((base.to_string(), tail.to_string()));
            }
        }
        None
    }

    /// Apply case config
    fn apply_casing(&self, s: String) -> String {
        if self.config.preserve_case { s } else { s.to_lowercase() }
    }

    /// Tokenize into words (handles punctuation, contractions, hashtags/mentions, emojis)
    fn tokenize_words(&self, text: &str) -> Vec<String> {
        let mut tokens = Vec::new();
        let chars: Vec<char> = text.chars().collect();
        let mut i = 0;

        while i < chars.len() {
            let ch = chars[i];
            if ch.is_whitespace() { i += 1; continue; }

            // Hashtags and mentions
            if ch == '#' || ch == '@' {
                let (tok, next_i) = Self::read_tag_token(&chars, i);
                tokens.push(self.apply_casing(tok));
                i = next_i;
                continue;
            }

            // Alphanumeric word possibly with internal apostrophe
            if ch.is_alphanumeric() {
                let mut buf = String::new();
                while i < chars.len() {
                    let c = chars[i];
                    if c.is_alphanumeric() || c == '\'' { buf.push(c); i += 1; } else { break; }
                }
                // Split contractions if present
                if let Some((a, b)) = Self::split_contraction(&buf) {
                    tokens.push(self.apply_casing(a));
                    tokens.push(self.apply_casing(b));
                } else {
                    tokens.push(self.apply_casing(buf));
                }
                continue;
            }

            // Punctuation vs emoji/other symbols
            if self.config.remove_punctuation && ch.is_ascii_punctuation() {
                i += 1; // skip
                continue;
            }

            // Keep symbol as its own token (includes punctuation if not removed and emojis)
            tokens.push(ch.to_string());
            i += 1;
        }
        
        tokens
    }

    /// Tokenize into sentences
    fn tokenize_sentences(&self, text: &str) -> Vec<String> {
        // Simple sentence splitting on common sentence endings
        let sentence_endings = ['.', '!', '?'];
        let mut sentences = Vec::new();
        let mut current = String::new();
        
        for ch in text.chars() {
            current.push(ch);
            if sentence_endings.contains(&ch) {
                let trimmed = current.trim();
                if !trimmed.is_empty() {
                    sentences.push(self.apply_casing(trimmed.to_string()));
                }
                current.clear();
            }
        }
        
        // Add any remaining text
        let trimmed = current.trim();
        if !trimmed.is_empty() {
            sentences.push(self.apply_casing(trimmed.to_string()));
        }
        
        sentences
    }

    /// Tokenize using custom regex
    fn tokenize_regex(&self, text: &str) -> Vec<String> {
        if let Some(ref pattern) = self.config.custom_regex {
            if let Ok(regex) = Regex::new(pattern) {
                regex.find_iter(text)
                    .map(|m| self.apply_casing(m.as_str().to_string()))
                    .collect()
            } else {
                // Fallback to word tokenization if regex is invalid
                self.tokenize_words(text)
            }
        } else {
            // Fallback to word tokenization if no custom regex
            self.tokenize_words(text)
        }
    }

    /// Tokenize and return with character offsets
    pub fn tokenize_with_offsets(&self, text: &str) -> Vec<(String, usize, usize)> {
        let tokens = self.tokenize(text);
        let mut result = Vec::new();
        let mut current_pos = 0;
        
        for token in tokens {
            if let Some(pos) = text[current_pos..].find(&token) {
                let start = current_pos + pos;
                let end = start + token.len();
                result.push((token, start, end));
                current_pos = end;
            }
        }
        
        result
    }

    /// Get n-grams from tokens
    pub fn ngrams(&self, tokens: &[String], n: usize) -> Vec<Vec<String>> {
        if n == 0 || tokens.len() < n {
            return Vec::new();
        }
        
        tokens.windows(n)
            .map(|window| window.to_vec())
            .collect()
    }

    /// Get bigrams (2-grams)
    pub fn bigrams(&self, tokens: &[String]) -> Vec<Vec<String>> {
        self.ngrams(tokens, 2)
    }

    /// Get trigrams (3-grams)
    pub fn trigrams(&self, tokens: &[String]) -> Vec<Vec<String>> {
        self.ngrams(tokens, 3)
    }
}

impl Default for Tokenizer {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_whitespace_tokenization() {
        let tokenizer = Tokenizer::with_config(TokenizerConfig {
            strategy: TokenizationStrategy::Whitespace,
            ..Default::default()
        });
        
        let text = "Hello world! This is a test.";
        let tokens = tokenizer.tokenize(text);
        assert_eq!(tokens, vec!["Hello", "world!", "This", "is", "a", "test."]);
    }

    #[test]
    fn test_word_tokenization() {
        let tokenizer = Tokenizer::new();
        let text = "Hello, world! This is a test.";
        let tokens = tokenizer.tokenize(text);
        assert!(tokens.contains(&"Hello".to_string()));
        assert!(tokens.contains(&",".to_string()));
    }

    #[test]
    fn test_sentence_tokenization() {
        let tokenizer = Tokenizer::with_config(TokenizerConfig {
            strategy: TokenizationStrategy::Sentence,
            preserve_case: true,
            remove_punctuation: false,
            custom_regex: None,
        });
        
        let text = "Hello world. This is a test. How are you?";
        let sentences = tokenizer.tokenize(text);
        assert_eq!(sentences.len(), 3);
    }

    #[test]
    fn test_ngrams() {
        let tokenizer = Tokenizer::new();
        let tokens = vec!["a".to_string(), "b".to_string(), "c".to_string(), "d".to_string()];
        let bigrams = tokenizer.bigrams(&tokens);
        assert_eq!(bigrams, vec![
            vec!["a".to_string(), "b".to_string()],
            vec!["b".to_string(), "c".to_string()],
            vec!["c".to_string(), "d".to_string()],
        ]);
    }

    #[test]
    fn test_contractions_emojis_tags() {
        let tokenizer = Tokenizer::new();
        let text = "I don't like this 🙂 but I love it! #awesome @user";
        let tokens = tokenizer.tokenize(text);
        // Contractions split
        assert!(tokens.windows(2).any(|w| w == ["don".to_string(), "'t".to_string()]));
        // Emoji kept
        assert!(tokens.contains(&"🙂".to_string()));
        // Hashtag and mention preserved
        assert!(tokens.contains(&"#awesome".to_string()));
        assert!(tokens.contains(&"@user".to_string()));
    }
}
