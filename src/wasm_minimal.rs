#[cfg(feature = "wasm")]
use wasm_bindgen::prelude::*;
#[cfg(feature = "wasm")]
use js_sys::{Array, Object};

use crate::tokenize::Tokenizer;
use crate::utils::{TextStats, TextNormalizer};

/// Minimal WASM-compatible tokenizer
#[cfg(feature = "wasm")]
#[wasm_bindgen]
pub struct WasmTokenizer {
    inner: Tokenizer,
}

#[cfg(feature = "wasm")]
#[wasm_bindgen]
impl WasmTokenizer {
    /// Create a new tokenizer
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        Self {
            inner: Tokenizer::new(),
        }
    }

    /// Tokenize text into words
    pub fn tokenize(&self, text: &str) -> Array {
        let tokens = self.inner.tokenize(text);
        let array = Array::new();
        for token in tokens {
            array.push(&JsValue::from_str(&token));
        }
        array
    }

    /// Tokenize text into sentences
    pub fn tokenize_sentences(&self, text: &str) -> Array {
        let config = crate::tokenize::TokenizerConfig {
            strategy: crate::tokenize::TokenizationStrategy::Sentence,
            ..Default::default()
        };
        let tokenizer = Tokenizer::with_config(config);
        let sentences = tokenizer.tokenize(text);
        let array = Array::new();
        for sentence in sentences {
            array.push(&JsValue::from_str(&sentence));
        }
        array
    }

    /// Generate n-grams from text
    pub fn ngrams(&self, text: &str, n: usize) -> Array {
        let tokens = self.inner.tokenize(text);
        let ngrams = self.inner.ngrams(&tokens, n);
        let array = Array::new();
        for ngram in ngrams {
            let ngram_array = Array::new();
            for token in ngram {
                ngram_array.push(&JsValue::from_str(&token));
            }
            array.push(&ngram_array);
        }
        array
    }
}

/// WASM-compatible text utilities
#[cfg(feature = "wasm")]
#[wasm_bindgen]
pub struct WasmTextUtils;

#[cfg(feature = "wasm")]
#[wasm_bindgen]
impl WasmTextUtils {
    /// Get text statistics
    pub fn get_stats(text: &str) -> Object {
        let obj = Object::new();
        js_sys::Reflect::set(&obj, &"word_count".into(), &JsValue::from_f64(TextStats::word_count(text) as f64)).unwrap();
        js_sys::Reflect::set(&obj, &"char_count".into(), &JsValue::from_f64(TextStats::char_count(text) as f64)).unwrap();
        js_sys::Reflect::set(&obj, &"sentence_count".into(), &JsValue::from_f64(TextStats::sentence_count(text) as f64)).unwrap();
        js_sys::Reflect::set(&obj, &"avg_word_length".into(), &JsValue::from_f64(TextStats::avg_word_length(text))).unwrap();
        obj
    }

    /// Normalize text
    pub fn normalize(text: &str) -> String {
        TextNormalizer::normalize(text)
    }

    /// Clean text for analysis
    pub fn clean_for_analysis(text: &str) -> String {
        TextNormalizer::clean_for_analysis(text)
    }

    /// Calculate string similarity
    pub fn levenshtein_distance(s1: &str, s2: &str) -> f64 {
        crate::utils::StringSimilarity::levenshtein_distance(s1, s2) as f64
    }

    /// Calculate cosine similarity
    pub fn cosine_similarity(s1: &str, s2: &str) -> f64 {
        crate::utils::StringSimilarity::cosine_similarity(s1, s2)
    }
}

/// Main WASM interface
#[cfg(feature = "wasm")]
#[wasm_bindgen]
pub fn init_panic_hook() {
    console_error_panic_hook::set_once();
}

/// Log a message to the console
#[cfg(feature = "wasm")]
#[wasm_bindgen]
pub fn log(message: &str) {
    web_sys::console::log_1(&JsValue::from_str(message));
}

/// Process text with basic NLP tools
#[cfg(feature = "wasm")]
#[wasm_bindgen]
pub fn process_text_basic(text: &str) -> Object {
    let result = Object::new();
    
    // Tokenize
    let tokenizer = WasmTokenizer::new();
    let tokens = tokenizer.tokenize(text);
    js_sys::Reflect::set(&result, &"tokens".into(), &tokens).unwrap();
    
    // Stats
    let stats = WasmTextUtils::get_stats(text);
    js_sys::Reflect::set(&result, &"stats".into(), &stats).unwrap();
    
    // Normalized text
    let normalized = WasmTextUtils::normalize(text);
    js_sys::Reflect::set(&result, &"normalized".into(), &JsValue::from_str(&normalized)).unwrap();
    
    result
}

// Placeholder implementations for when WASM feature is not enabled
#[cfg(not(feature = "wasm"))]
pub struct WasmTokenizer;
#[cfg(not(feature = "wasm"))]
impl WasmTokenizer {
    pub fn new() -> Self { Self }
    pub fn tokenize(&self, _text: &str) -> Vec<String> { vec![] }
    pub fn tokenize_sentences(&self, _text: &str) -> Vec<String> { vec![] }
    pub fn ngrams(&self, _text: &str, _n: usize) -> Vec<Vec<String>> { vec![] }
}

#[cfg(not(feature = "wasm"))]
pub struct WasmTextUtils;
#[cfg(not(feature = "wasm"))]
impl WasmTextUtils {
    pub fn get_stats(_text: &str) -> (usize, usize, usize, f64) { (0, 0, 0, 0.0) }
    pub fn normalize(_text: &str) -> String { String::new() }
    pub fn clean_for_analysis(_text: &str) -> String { String::new() }
    pub fn levenshtein_distance(_s1: &str, _s2: &str) -> f64 { 0.0 }
    pub fn cosine_similarity(_s1: &str, _s2: &str) -> f64 { 0.0 }
}
