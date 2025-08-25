#[cfg(feature = "wasm")]
use wasm_bindgen::prelude::*;
#[cfg(feature = "wasm")]
use js_sys::{Array, Object};
#[cfg(feature = "wasm")]
use web_sys::console;

use crate::tokenize::Tokenizer;
use crate::stem::Stemmer;
use crate::pos::POSTagger;
use crate::sentiment::SentimentAnalyzer;
use crate::ner::NERTagger;
use crate::utils::{TextStats, TextNormalizer, LanguageDetector};

/// WASM-compatible tokenizer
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

/// WASM-compatible stemmer
#[cfg(feature = "wasm")]
#[wasm_bindgen]
pub struct WasmStemmer {
    inner: Stemmer,
}

#[cfg(feature = "wasm")]
#[wasm_bindgen]
impl WasmStemmer {
    /// Create a new stemmer for the specified language
    #[wasm_bindgen(constructor)]
    pub fn new(language: &str) -> Result<WasmStemmer, JsValue> {
        let stemmer = Stemmer::new(language)
            .map_err(|e| JsValue::from_str(&format!("Failed to create stemmer: {}", e)))?;
        Ok(Self { inner: stemmer })
    }

    /// Stem a single word
    pub fn stem(&self, word: &str) -> String {
        self.inner.stem(word)
    }

    /// Stem multiple words
    pub fn stem_words(&self, words: &Array) -> Array {
        let result = Array::new();
        for i in 0..words.length() {
            if let Some(word) = words.get(i).as_string() {
                let stemmed = self.inner.stem(&word);
                result.push(&JsValue::from_str(&stemmed));
            }
        }
        result
    }
}

/// WASM-compatible POS tagger
#[cfg(feature = "wasm")]
#[wasm_bindgen]
pub struct WasmPOSTagger {
    inner: POSTagger,
}

#[cfg(feature = "wasm")]
#[wasm_bindgen]
impl WasmPOSTagger {
    /// Create a new POS tagger
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        Self {
            inner: POSTagger::new(),
        }
    }

    /// Tag a sentence
    pub fn tag_sentence(&self, words: &Array) -> Array {
        let mut word_vec = Vec::new();
        for i in 0..words.length() {
            if let Some(word) = words.get(i).as_string() {
                word_vec.push(word);
            }
        }

        let tagged = self.inner.tag_sentence(&word_vec);
        let result = Array::new();
        for tw in tagged {
            let obj = Object::new();
            js_sys::Reflect::set(&obj, &"word".into(), &JsValue::from_str(&tw.word)).unwrap();
            js_sys::Reflect::set(&obj, &"tag".into(), &JsValue::from_str(&tw.tag.to_string())).unwrap();
            result.push(&obj);
        }
        result
    }
}

/// WASM-compatible sentiment analyzer
#[cfg(feature = "wasm")]
#[wasm_bindgen]
pub struct WasmSentimentAnalyzer {
    inner: SentimentAnalyzer,
}

#[cfg(feature = "wasm")]
#[wasm_bindgen]
impl WasmSentimentAnalyzer {
    /// Create a new sentiment analyzer
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        Self {
            inner: SentimentAnalyzer::new(),
        }
    }

    /// Analyze sentiment of text
    pub fn analyze(&self, text: &str) -> Object {
        let result = self.inner.analyze(text);
        let obj = Object::new();
        js_sys::Reflect::set(&obj, &"score".into(), &JsValue::from_f64(result.score)).unwrap();
        js_sys::Reflect::set(&obj, &"label".into(), &JsValue::from_str(&result.label.to_string())).unwrap();
        obj
    }
}

/// WASM-compatible NER tagger
#[cfg(feature = "wasm")]
#[wasm_bindgen]
pub struct WasmNERTagger {
    inner: NERTagger,
}

#[cfg(feature = "wasm")]
#[wasm_bindgen]
impl WasmNERTagger {
    /// Create a new NER tagger
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        Self {
            inner: NERTagger::new(),
        }
    }

    /// Extract entities from text
    pub fn extract_entities(&self, text: &str) -> Array {
        let entities = self.inner.tag(text);
        let result = Array::new();
        for entity in entities {
            let obj = Object::new();
            js_sys::Reflect::set(&obj, &"text".into(), &JsValue::from_str(&entity.text)).unwrap();
            js_sys::Reflect::set(&obj, &"entity_type".into(), &JsValue::from_str(&entity.entity_type.to_string())).unwrap();
            js_sys::Reflect::set(&obj, &"start".into(), &JsValue::from_f64(entity.start as f64)).unwrap();
            js_sys::Reflect::set(&obj, &"end".into(), &JsValue::from_f64(entity.end as f64)).unwrap();
            result.push(&obj);
        }
        result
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

    /// Detect language
    pub fn detect_language(text: &str) -> JsValue {
        if let Some(lang) = LanguageDetector::detect(text) {
            JsValue::from_str(&lang.to_string())
        } else {
            JsValue::NULL
        }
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
    console::log_1(&JsValue::from_str(message));
}

/// Process text with multiple NLP tools
#[cfg(feature = "wasm")]
#[wasm_bindgen]
pub fn process_text(text: &str) -> Object {
    let result = Object::new();
    
    // Tokenize
    let tokenizer = WasmTokenizer::new();
    let tokens = tokenizer.tokenize(text);
    js_sys::Reflect::set(&result, &"tokens".into(), &tokens).unwrap();
    
    // Stem
    if let Ok(stemmer) = WasmStemmer::new("english") {
        let stemmed = stemmer.stem_words(&tokens);
        js_sys::Reflect::set(&result, &"stemmed".into(), &stemmed).unwrap();
    }
    
    // POS tag
    let pos_tagger = WasmPOSTagger::new();
    let tagged = pos_tagger.tag_sentence(&tokens);
    js_sys::Reflect::set(&result, &"pos_tags".into(), &tagged).unwrap();
    
    // Sentiment
    let sentiment_analyzer = WasmSentimentAnalyzer::new();
    let sentiment = sentiment_analyzer.analyze(text);
    js_sys::Reflect::set(&result, &"sentiment".into(), &sentiment).unwrap();
    
    // NER
    let ner_tagger = WasmNERTagger::new();
    let entities = ner_tagger.extract_entities(text);
    js_sys::Reflect::set(&result, &"entities".into(), &entities).unwrap();
    
    // Stats
    let stats = WasmTextUtils::get_stats(text);
    js_sys::Reflect::set(&result, &"stats".into(), &stats).unwrap();
    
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
pub struct WasmStemmer;
#[cfg(not(feature = "wasm"))]
impl WasmStemmer {
    pub fn new(_language: &str) -> Result<Self, String> { Ok(Self) }
    pub fn stem(&self, _word: &str) -> String { String::new() }
    pub fn stem_words(&self, _words: &[String]) -> Vec<String> { vec![] }
}

#[cfg(not(feature = "wasm"))]
pub struct WasmPOSTagger;
#[cfg(not(feature = "wasm"))]
impl WasmPOSTagger {
    pub fn new() -> Self { Self }
    pub fn tag_sentence(&self, _words: &[String]) -> Vec<(String, String)> { vec![] }
}

#[cfg(not(feature = "wasm"))]
pub struct WasmSentimentAnalyzer;
#[cfg(not(feature = "wasm"))]
impl WasmSentimentAnalyzer {
    pub fn new() -> Self { Self }
    pub fn analyze(&self, _text: &str) -> (f64, String) { (0.0, String::new()) }
}

#[cfg(not(feature = "wasm"))]
pub struct WasmNERTagger;
#[cfg(not(feature = "wasm"))]
impl WasmNERTagger {
    pub fn new() -> Self { Self }
    pub fn extract_entities(&self, _text: &str) -> Vec<(String, String, usize, usize)> { vec![] }
}

#[cfg(not(feature = "wasm"))]
pub struct WasmTextUtils;
#[cfg(not(feature = "wasm"))]
impl WasmTextUtils {
    pub fn get_stats(_text: &str) -> (usize, usize, usize, f64) { (0, 0, 0, 0.0) }
    pub fn normalize(_text: &str) -> String { String::new() }
    pub fn clean_for_analysis(_text: &str) -> String { String::new() }
    pub fn detect_language(_text: &str) -> Option<String> { None }
    pub fn levenshtein_distance(_s1: &str, _s2: &str) -> f64 { 0.0 }
    pub fn cosine_similarity(_s1: &str, _s2: &str) -> f64 { 0.0 }
}
