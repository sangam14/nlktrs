use std::collections::HashMap;
use unicode_normalization::UnicodeNormalization;
use whatlang::Lang;
use crate::error::{NlktrsError, NlktrsResult};

/// Text normalization utilities
pub struct TextNormalizer;

impl TextNormalizer {
    /// Normalize text using Unicode normalization
    pub fn normalize(text: &str, form: NormalizationForm) -> String {
        match form {
            NormalizationForm::NFC => text.nfc().collect(),
            NormalizationForm::NFD => text.nfd().collect(),
            NormalizationForm::NFKC => text.nfkc().collect(),
            NormalizationForm::NFKD => text.nfkd().collect(),
        }
    }
    
    /// Remove extra whitespace
    pub fn remove_extra_whitespace(text: &str) -> String {
        text.split_whitespace().collect::<Vec<&str>>().join(" ")
    }
    
    /// Convert to lowercase
    pub fn to_lowercase(text: &str) -> String {
        text.to_lowercase()
    }
    
    /// Convert to uppercase
    pub fn to_uppercase(text: &str) -> String {
        text.to_uppercase()
    }
    
    /// Capitalize first letter of each word
    pub fn title_case(text: &str) -> String {
        text.split_whitespace()
            .map(|word| {
                let mut chars = word.chars();
                if let Some(first) = chars.next() {
                    let mut result = first.to_uppercase().collect::<String>();
                    for c in chars {
                        result.push_str(&c.to_lowercase().collect::<String>());
                    }
                    result
                } else {
                    word.to_string()
                }
            })
            .collect::<Vec<String>>()
            .join(" ")
    }
    
    /// Remove punctuation
    pub fn remove_punctuation(text: &str) -> String {
        text.chars()
            .filter(|c| !c.is_ascii_punctuation())
            .collect()
    }
    
    /// Remove numbers
    pub fn remove_numbers(text: &str) -> String {
        text.chars()
            .filter(|c| !c.is_numeric())
            .collect()
    }
    
    /// Remove stop words
    pub fn remove_stop_words(text: &str, language: &str) -> String {
        let stop_words = get_stop_words(language);
        text.split_whitespace()
            .filter(|word| !stop_words.contains(&word.to_lowercase().as_str()))
            .collect::<Vec<&str>>()
            .join(" ")
    }
}

/// Unicode normalization forms
#[derive(Debug, Clone, Copy)]
pub enum NormalizationForm {
    NFC,  // Normalization Form Canonical Composition
    NFD,  // Normalization Form Canonical Decomposition
    NFKC, // Normalization Form Compatibility Composition
    NFKD, // Normalization Form Compatibility Decomposition
}

/// Language detection utilities
pub struct LanguageDetector;

impl LanguageDetector {
    /// Detect language of text
    pub fn detect(text: &str) -> Option<Lang> {
        whatlang::detect(text).map(|info| info.lang())
    }
    
    /// Detect language with confidence
    pub fn detect_with_confidence(text: &str) -> Option<(Lang, f64)> {
        whatlang::detect(text).map(|info| (info.lang(), info.confidence()))
    }
    
    /// Check if text is in a specific language
    pub fn is_language(text: &str, language: Lang) -> bool {
        whatlang::detect(text)
            .map(|info| info.lang() == language)
            .unwrap_or(false)
    }
}

/// Text statistics utilities
pub struct TextStats;

impl TextStats {
    /// Count characters
    pub fn char_count(text: &str) -> usize {
        text.chars().count()
    }
    
    /// Count words
    pub fn word_count(text: &str) -> usize {
        text.split_whitespace().count()
    }
    
    /// Count sentences
    pub fn sentence_count(text: &str) -> usize {
        text.split(|c| c == '.' || c == '!' || c == '?')
            .filter(|s| !s.trim().is_empty())
            .count()
    }
    
    /// Count paragraphs
    pub fn paragraph_count(text: &str) -> usize {
        text.split("\n\n").count()
    }
    
    /// Calculate average word length
    pub fn avg_word_length(text: &str) -> f64 {
        let words: Vec<&str> = text.split_whitespace().collect();
        if words.is_empty() {
            return 0.0;
        }
        
        let total_length: usize = words.iter().map(|word| word.len()).sum();
        total_length as f64 / words.len() as f64
    }
    
    /// Calculate reading time (words per minute)
    pub fn reading_time(text: &str, words_per_minute: f64) -> f64 {
        let word_count = Self::word_count(text);
        word_count as f64 / words_per_minute
    }
    
    /// Get character frequency
    pub fn char_frequency(text: &str) -> HashMap<char, usize> {
        let mut freq = HashMap::new();
        for ch in text.chars() {
            *freq.entry(ch).or_insert(0) += 1;
        }
        freq
    }
    
    /// Get word frequency
    pub fn word_frequency(text: &str) -> HashMap<String, usize> {
        let mut freq = HashMap::new();
        for word in text.split_whitespace() {
            let word_lower = word.to_lowercase();
            *freq.entry(word_lower).or_insert(0) += 1;
        }
        freq
    }
}

/// String similarity utilities
pub struct StringSimilarity;

impl StringSimilarity {
    /// Calculate Levenshtein distance
    pub fn levenshtein_distance(s1: &str, s2: &str) -> usize {
        let len1 = s1.chars().count();
        let len2 = s2.chars().count();
        
        if len1 == 0 {
            return len2;
        }
        if len2 == 0 {
            return len1;
        }
        
        let mut matrix = vec![vec![0; len2 + 1]; len1 + 1];
        
        for i in 0..=len1 {
            matrix[i][0] = i;
        }
        for j in 0..=len2 {
            matrix[0][j] = j;
        }
        
        let chars1: Vec<char> = s1.chars().collect();
        let chars2: Vec<char> = s2.chars().collect();
        
        for i in 1..=len1 {
            for j in 1..=len2 {
                let cost = if chars1[i - 1] == chars2[j - 1] { 0 } else { 1 };
                matrix[i][j] = (matrix[i - 1][j] + 1)
                    .min(matrix[i][j - 1] + 1)
                    .min(matrix[i - 1][j - 1] + cost);
            }
        }
        
        matrix[len1][len2]
    }
    
    /// Calculate Jaro-Winkler similarity
    pub fn jaro_winkler_similarity(s1: &str, s2: &str) -> f64 {
        if s1 == s2 {
            return 1.0;
        }
        
        let len1 = s1.chars().count();
        let len2 = s2.chars().count();
        
        if len1 == 0 || len2 == 0 {
            return 0.0;
        }
        
        let max_dist = (len1.max(len2) / 2) - 1;
        if max_dist < 0 {
            return 0.0;
        }
        
        let chars1: Vec<char> = s1.chars().collect();
        let chars2: Vec<char> = s2.chars().collect();
        
        let mut s1_matches = vec![false; len1];
        let mut s2_matches = vec![false; len2];
        
        let mut matches = 0;
        let mut transpositions = 0;
        
        for i in 0..len1 {
            let start = if i > max_dist { i - max_dist } else { 0 };
            let end = (i + max_dist + 1).min(len2);
            
            for j in start..end {
                if !s2_matches[j] && chars1[i] == chars2[j] {
                    s1_matches[i] = true;
                    s2_matches[j] = true;
                    matches += 1;
                    break;
                }
            }
        }
        
        if matches == 0 {
            return 0.0;
        }
        
        let mut k = 0;
        for i in 0..len1 {
            if s1_matches[i] {
                while !s2_matches[k] {
                    k += 1;
                }
                if chars1[i] != chars2[k] {
                    transpositions += 1;
                }
                k += 1;
            }
        }
        
        let jaro = (matches as f64 / len1 as f64
            + matches as f64 / len2 as f64
            + (matches - transpositions / 2) as f64 / matches as f64) / 3.0;
        
        // Winkler modification
        let prefix_length = chars1.iter()
            .zip(chars2.iter())
            .take(4)
            .take_while(|(a, b)| a == b)
            .count();
        
        jaro + 0.1 * prefix_length as f64 * (1.0 - jaro)
    }
    
    /// Calculate cosine similarity
    pub fn cosine_similarity(s1: &str, s2: &str) -> f64 {
        let freq1 = TextStats::word_frequency(s1);
        let freq2 = TextStats::word_frequency(s2);
        
        let all_words: std::collections::HashSet<&String> = freq1.keys().chain(freq2.keys()).collect();
        
        let mut dot_product = 0.0;
        let mut norm1 = 0.0;
        let mut norm2 = 0.0;
        
        for word in all_words {
            let f1 = freq1.get(word).unwrap_or(&0);
            let f2 = freq2.get(word).unwrap_or(&0);
            
            dot_product += (*f1 as f64) * (*f2 as f64);
            norm1 += (*f1 as f64).powi(2);
            norm2 += (*f2 as f64).powi(2);
        }
        
        if norm1 == 0.0 || norm2 == 0.0 {
            return 0.0;
        }
        
        dot_product / (norm1.sqrt() * norm2.sqrt())
    }
}

/// Get stop words for a language
pub fn get_stop_words(language: &str) -> Vec<&'static str> {
    match language.to_lowercase().as_str() {
        "english" | "en" => vec![
            "the", "a", "an", "and", "or", "but", "in", "on", "at", "to", "for", "of", "with", "by",
            "is", "are", "was", "were", "be", "been", "being", "have", "has", "had", "do", "does", "did",
            "will", "would", "could", "should", "may", "might", "must", "can", "this", "that", "these", "those",
            "i", "you", "he", "she", "it", "we", "they", "me", "him", "her", "us", "them",
            "my", "your", "his", "her", "its", "our", "their", "mine", "yours", "hers", "ours", "theirs",
        ],
        "spanish" | "es" => vec![
            "el", "la", "los", "las", "un", "una", "unos", "unas", "y", "o", "pero", "en", "sobre", "a", "para", "de", "con", "por",
            "es", "son", "era", "eran", "ser", "sido", "siendo", "tener", "tiene", "tenía", "hacer", "hace", "hacía",
        ],
        "french" | "fr" => vec![
            "le", "la", "les", "un", "une", "des", "et", "ou", "mais", "dans", "sur", "à", "pour", "de", "avec", "par",
            "est", "sont", "était", "étaient", "être", "été", "étant", "avoir", "a", "avait", "faire", "fait", "faisait",
        ],
        _ => vec![], // Return empty vector for unsupported languages
    }
}

/// Text cleaning utilities
pub struct TextCleaner;

impl TextCleaner {
    /// Clean text by removing extra whitespace and normalizing
    pub fn clean(text: &str) -> String {
        let normalized = TextNormalizer::normalize(text, NormalizationForm::NFC);
        TextNormalizer::remove_extra_whitespace(&normalized)
    }
    
    /// Clean text for analysis (remove punctuation, lowercase, etc.)
    pub fn clean_for_analysis(text: &str) -> String {
        let cleaned = Self::clean(text);
        let no_punct = TextNormalizer::remove_punctuation(&cleaned);
        TextNormalizer::to_lowercase(&no_punct)
    }
    
    /// Remove HTML tags
    pub fn remove_html_tags(text: &str) -> String {
        let mut result = String::new();
        let mut in_tag = false;
        
        for ch in text.chars() {
            match ch {
                '<' => in_tag = true,
                '>' => in_tag = false,
                _ if !in_tag => result.push(ch),
                _ => {}
            }
        }
        
        result
    }
    
    /// Remove URLs
    pub fn remove_urls(text: &str) -> String {
        match regex::Regex::new(r"https?://[^\s]+") {
            Ok(url_regex) => url_regex.replace_all(text, "").to_string(),
            Err(_) => text.to_string(), // Return original text if regex fails
        }
    }
    
    /// Remove email addresses
    pub fn remove_emails(text: &str) -> String {
        match regex::Regex::new(r"\b[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Z|a-z]{2,}\b") {
            Ok(email_regex) => email_regex.replace_all(text, "").to_string(),
            Err(_) => text.to_string(), // Return original text if regex fails
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_text_normalization() {
        let text = "Hello   World!";
        let normalized = TextNormalizer::remove_extra_whitespace(text);
        assert_eq!(normalized, "Hello World!");
    }

    #[test]
    fn test_text_stats() {
        let text = "Hello world. This is a test.";
        assert_eq!(TextStats::word_count(text), 6);
        // Sentence count includes the last sentence even if it doesn't end with punctuation
        assert_eq!(TextStats::sentence_count(text), 2);
    }

    #[test]
    fn test_string_similarity() {
        let s1 = "hello";
        let s2 = "helo";
        let distance = StringSimilarity::levenshtein_distance(s1, s2);
        assert_eq!(distance, 1);
    }

    #[test]
    fn test_stop_words() {
        let stop_words = get_stop_words("english");
        assert!(stop_words.contains(&"the"));
        assert!(stop_words.contains(&"and"));
    }

    #[test]
    fn test_text_cleaning() {
        let text = "  Hello   World!  ";
        let cleaned = TextCleaner::clean(text);
        assert_eq!(cleaned, "Hello World!");
    }
}
