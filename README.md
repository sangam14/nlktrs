# NLKTRS - Natural Language Toolkit for Rust

A comprehensive natural language processing library for Rust, inspired by NLTK (Natural Language Toolkit). This library provides tools for text processing, tokenization, stemming, part-of-speech tagging, and more.

## Features

- **Tokenization**: Multiple tokenization strategies (word, sentence, regex-based) with Unicode support
- **Stemming**: Porter, Snowball, and other stemming algorithms
- **Part-of-Speech Tagging**: Rule-based and HMM-based statistical POS tagging
- **Corpus Management**: Load, analyze, and manage text corpora with multiple formats (plaintext, JSONL, CSV, TSV, XML)
- **Corpus Registry**: Metadata-driven corpus management with validation rules
- **Text Utilities**: Normalization, cleaning, statistics, and similarity measures
- **Language Detection**: Automatic language detection using whatlang
- **Named Entity Recognition**: Rule-based NER for PERSON, ORG, LOC, DATE entities
- **Sentiment Analysis**: Lexicon-based sentiment analysis with negation handling
- **Resource Management (optional)**: Download and manage NLP resources behind the `download-resources` feature flag
- **Python Bindings (optional)**: Python integration via pyo3
- **CLI Tool**: Command-line interface for common NLP tasks

## Installation

Add this to your `Cargo.toml`:

```toml
[dependencies]
nlktrs = "0.1.0"
```

Optional feature flags:

```toml
[dependencies]
nlktrs = { version = "0.1.0", features = ["download-resources", "python"] }
```

- **download-resources**: Enables `reqwest`, `tokio`, and `dirs` for downloading corpora/resources.
- **python**: Enables Python bindings via pyo3.

## Quick Start (sync, no features required)

```rust
use nlktrs::*;

fn main() -> NlktrsResult<()> {
    // Tokenize text
    let text = "Hello world! This is a test.";
    let tokenizer = Tokenizer::new();
    let tokens = tokenizer.tokenize(text);
    println!("Tokens: {:?}", tokens);

    // Stem words
    let stemmer = Stemmer::new("english")?;
    let stemmed: Vec<String> = tokens.iter().map(|t| stemmer.stem(t)).collect();
    println!("Stemmed: {:?}", stemmed);

    // POS tagging
    let pos_tagger = POSTagger::new();
    let tagged = pos_tagger.tag_sentence(&tokens);
    for tw in tagged {
        println!("{} -> {}", tw.word, tw.tag.to_string());
    }

    Ok(())
}
```

## Enabling downloads (optional)

To use the built-in download manager and resource loaders, enable the `download-resources` feature:

```bash
# Build with download support
env RUSTFLAGS="" cargo build --features download-resources

# Or run checks/tests with the feature enabled
cargo check --features download-resources
cargo test  --features download-resources
```

Example usage when downloads are enabled:

```rust
// Requires: --features download-resources
use nlktrs::download::*;
use nlktrs::NlktrsResult;

#[tokio::main]
async fn main() -> NlktrsResult<()> {
    let manager = DownloadManager::with_builtin_resources()?;

    // List resources
    for res in manager.list_resources() {
        println!("{}: {}", res.name, res.description);
    }

    // Download stopwords
    let path = manager.download("stopwords").await?;
    println!("Downloaded to: {}", path.display());
    Ok(())
}
```

## Examples

Run the comprehensive example (no features required):

```bash
cargo run --example basic_usage
```

Enable downloads and then use download APIs in your own examples/binaries:

```bash
cargo run --features download-resources --example your_example
```

## Core Modules

### Tokenization

```rust
use nlktrs::tokenize::*;

let tokenizer = Tokenizer::new();

// Word tokenization
let tokens = tokenizer.tokenize("Hello, world!");
// ["Hello", ",", "world", "!"]

// Sentence tokenization
let sentences = Tokenizer::with_config(TokenizerConfig {
    strategy: TokenizationStrategy::Sentence,
    ..Default::default()
}).tokenize("Hello world. How are you?");
// ["Hello world.", "How are you?"]

// N-grams
let bigrams = tokenizer.bigrams(&tokens);
let trigrams = tokenizer.trigrams(&tokens);
```

### Stemming

```rust
use nlktrs::stem::*;

let stemmer = Stemmer::new("english")?;

// Stem individual words
let s1 = stemmer.stem("running"); // "run"
let s2 = stemmer.stem("jumps");   // "jump"

// Stem multiple words
let words = vec!["running".to_string(), "jumps".to_string()];
let stemmed_words = stemmer.stem_words(&words);
```

### Part-of-Speech Tagging

```rust
use nlktrs::pos::*;

let tagger = POSTagger::new();

// Tag individual words
let tag = tagger.tag_word("running"); // POSTag::Gerund

// Tag sentences
let words = vec!["The".to_string(), "quick".to_string(), "fox".to_string()];
let tagged = tagger.tag_sentence(&words);

for word in tagged {
    println!("{} -> {}", word.word, word.tag.to_string());
}
```

### Corpus Management

```rust
use nlktrs::corpus::*;

// Create a new corpus
let mut corpus = Corpus::new("my_corpus".to_string());

// Add documents
corpus.add_document(Document::new(
    "doc1".to_string(),
    "This is the first document.".to_string()
));

// Get statistics
corpus.update_stats();
let stats = corpus.get_stats();
println!("Document count: {}", stats.document_count);
println!("Total words: {}", stats.total_words);
```

### Text Utilities

```rust
use nlktrs::utils::*;

// Text statistics
let text = "Hello world!";
let word_count = TextStats::word_count(text);
let char_count = TextStats::char_count(text);
let avg_length = TextStats::avg_word_length(text);

// Text cleaning
let cleaned = TextCleaner::clean("  Hello   World!  ");
// "Hello World!"

let for_analysis = TextCleaner::clean_for_analysis("Hello, World!");
// "hello world"

// Language detection
if let Some(lang) = LanguageDetector::detect("Hello world") {
    println!("Language: {:?}", lang);
}

// String similarity
let distance = StringSimilarity::levenshtein_distance("hello", "helo");
let similarity = StringSimilarity::cosine_similarity("hello world", "world hello");
```

### Corpus Management

NLKTRS provides comprehensive corpus management with support for multiple formats and metadata-driven organization.

```rust
use nlktrs::corpus::*;

// Create a corpus registry
let mut registry = CorpusRegistry::new();

// Register a plaintext corpus
registry.register(CorpusMeta {
    name: "my_corpus".to_string(),
    description: "My text corpus".to_string(),
    license: Some("MIT".to_string()),
    source_url: Some("https://example.com".to_string()),
    format: CorpusFormat::PlainText,
    path: PathBuf::from("./data/corpus"),
    language: Some("en".to_string()),
    domain: Some("news".to_string()),
    size_estimate: Some(1000),
    validation_rules: Some(CorpusValidationRules {
        min_document_length: Some(10),
        max_document_length: Some(10000),
        required_fields: vec!["author".to_string()],
        allowed_languages: vec!["en".to_string()],
        forbidden_words: vec!["spam".to_string()],
    }),
});

// Load and analyze corpus
let corpus = registry.load("my_corpus")?;
let stats = corpus.get_stats();
println!("Documents: {}, Words: {}", stats.document_count, stats.total_words);

// Filter documents
let english_docs = corpus.filter_by_language("en");
let tagged_docs = corpus.filter_by_tag("important");
let recent_docs = corpus.filter_by_date_range("2023-01-01", "2023-12-31");

// Create sub-corpus
let short_docs = corpus.create_subcorpus("short", |doc| doc.word_count() < 100);

// Export to different formats
corpus.export_jsonl("./output/corpus.jsonl")?;
corpus.export_csv("./output/corpus.csv")?;
```

#### Supported Formats

- **PlainText**: Direct text files or directories of `.txt`/`.md` files
- **JSONL**: JSON Lines format with flexible field mapping
- **CSV**: Comma-separated values with configurable content field
- **TSV**: Tab-separated values
- **XML**: XML files with XPath expressions (basic support)
- **Parquet**: Columnar format (placeholder implementation)

#### Corpus Validation

Define validation rules to ensure corpus quality:

```rust
let rules = CorpusValidationRules {
    min_document_length: Some(50),      // Minimum document length
    max_document_length: Some(5000),    // Maximum document length
    required_fields: vec!["author", "date"], // Required metadata fields
    allowed_languages: vec!["en", "es"],     // Allowed languages
    forbidden_words: vec!["spam", "ad"],     // Forbidden content
};

// Load with validation
let corpus = registry.load_with_validation("my_corpus")?;
```

### Resource Management (optional)

This module is available only when the `download-resources` feature is enabled.

- `DownloadManager::with_builtin_resources()` - Create a manager with known resources
- `download(resource)` - Download a named resource (async)
- `list_resources()` - Inspect available resources

## CLI

A small CLI is included for quick experiments.

Build and run:

```bash
cargo build

# Tokenize words
cargo run --bin nlktrs -- tokenize "I don't like this 🙂"

# Sentence tokenize
cargo run --bin nlktrs -- tokenize --sentence "One. Two?"

# Stem (English)
cargo run --bin nlktrs -- stem "running jumps quickly"

# POS (rule-based)
cargo run --bin nlktrs -- pos "The quick fox"

# Text stats
cargo run --bin nlktrs -- stats "Hello world!"

# Sentiment
cargo run --bin nlktrs -- sentiment "I love this but not the price"

# NER
cargo run --bin nlktrs -- ner "John Doe joined Acme Corp in New York on 12/10/2022"

# Corpus stats
cargo run --bin nlktrs -- corpus-stats --path ./data/corpus --format plaintext
cargo run --bin nlktrs -- corpus-stats --path ./data/docs.jsonl --format jsonl
cargo run --bin nlktrs -- corpus-stats --path ./data/docs.csv --format csv --content-field text
```

## WebAssembly Support

NLKTRS provides WebAssembly compilation for browser-based NLP processing.

### Build WASM Module

```bash
# Install wasm-pack
cargo install wasm-pack

# Build for web
wasm-pack build . --target web --out-dir web/pkg --features wasm --no-default-features
```

### Web Demo

A complete web demo is available in the `web/` directory:

```bash
cd web
npm run build  # Build WASM module
npm run serve  # Start development server
```

Then open `http://localhost:8080` in your browser.

### WASM Features

- **Tokenization**: Word and sentence tokenization
- **Text Statistics**: Word count, character count, sentence count
- **Text Normalization**: Unicode normalization and cleaning
- **String Similarity**: Levenshtein distance and cosine similarity

### JavaScript API

```javascript
import init, { WasmTokenizer, WasmTextUtils, process_text_basic } from './pkg/nlktrs.js';

// Initialize
await init();

// Tokenize text
const tokenizer = new WasmTokenizer();
const tokens = tokenizer.tokenize("Hello world!");

// Get text statistics
const stats = WasmTextUtils.get_stats("Hello world!");

// Process text with multiple tools
const result = process_text_basic("Hello world!");
```

## Python bindings (PyO3)

NLKTRS provides optional Python bindings using PyO3 + maturin.

### Build wheel

```bash
# Requires Python 3.8+, pip and Rust toolchain
pip install maturin

# Build a Python wheel
maturin build --release
# Wheel will appear under target/wheels/
```

### Install for development

```bash
# From the project root
pip install -e .
```

### Use from Python

```python
import nlktrs_py as nlktrs

# Tokenize
tok = nlktrs.PyTokenizer()
print(tok.tokenize("Hello, world!"))

# Stem
stemmer = nlktrs.PyStemmer("english")
print(stemmer.stem("running"))

# POS (rule-based)
pos = nlktrs.PyPOSTagger()
print(pos.tag("The quick brown fox"))

# Sentiment
sa = nlktrs.PySentiment()
print(sa.analyze("I love this, but not the price"))

# NER
ner = nlktrs.PyNER()
print(ner.tag("John Doe joined Acme Corp in New York on 12/10/2022"))
```

Notes:
- If building the Rust crate with Python bindings directly, enable the `python` feature:

```bash
cargo build --features python
```

## Development

- Build: `cargo build`
- Check: `cargo check`
- Test: `cargo test`
- Run example: `cargo run --example basic_usage`
- With downloads: `cargo check --features download-resources`

## Performance

NLKTRS is designed for performance with Rust's zero-cost abstractions:

- Efficient tokenization using regex and Unicode segmentation
- Fast stemming algorithms
- Memory-efficient corpus management
- Optimized string similarity calculations

## Contributing

Contributions are welcome! Please feel free to submit a Pull Request. For major changes, please open an issue first to discuss what you would like to change.

## License

This project is licensed under the MIT License - see the LICENSE file for details.

## Acknowledgments

- Inspired by NLTK (Natural Language Toolkit)
- Uses various open-source libraries for language processing
- Built with Rust's excellent ecosystem

## Roadmap

### Near-term (v0.2.x)
- [ ] Add Named Entity Recognition (rule-based baseline)
  - [ ] Simple pattern/regex-based recognizers: PERSON, ORG, LOC, DATE
  - [ ] Configurable `Entity` struct and `NERTagger` API
  - [ ] Evaluation on a tiny sample set; precision/recall reported in README
  - Acceptance: `ner::NERTagger::tag(text)` returns spans and types; unit tests cover common patterns
- [ ] Add Sentiment Analysis (lexicon-based baseline)
  - [ ] Built-in polarity lexicon with negation handling
  - [ ] `SentimentAnalyzer::analyze(text) -> {score, label}`
  - [ ] Language-agnostic fallback with English default
  - Acceptance: deterministic outputs on fixtures; documented thresholds
- [ ] Improve tokenization (robust Unicode, contractions, emojis)
  - [ ] Unicode-aware word boundaries (retain emojis, hashtags, mentions)
  - [ ] Contraction splitting for English (e.g., "don't" → "do" + "n't")
  - [ ] Config flags: preserve_emojis, split_contractions
  - Acceptance: golden tests for edge cases; performance benchmark updated
- [ ] Expand POS tagger with HMM baseline and Viterbi decoding
  - [ ] Add `HMMPOSTagger` with train/infer APIs using `ndarray`
  - [ ] Smoothing options (add-k, Witten-Bell)
  - [ ] Export/import model to JSON/CBOR
  - Acceptance: matches or exceeds rule-based accuracy on sample corpus
- [ ] Add serialization for models/resources (JSON/CBOR)
  - [ ] Shared `serialize` utilities behind `serde`
  - [ ] Versioned model headers; compatibility checks
  - Acceptance: round-trip tests for POS/NER/Sentiment models
- [ ] CLI utility: tokenize, stem, pos, stats
  - [ ] `nlktrs` binary with subcommands: `tokenize`, `stem`, `pos`, `stats`
  - [ ] Support reading from file/stdin; JSON/pretty output
  - Acceptance: snapshot tests for outputs; usage documented in README
- [ ] WASM build target and example
  - [ ] `wasm32-unknown-unknown` build for tokenize/stem/stats
  - [ ] Minimal web demo showing tokenization and sentiment
  - Acceptance: build instruction and live example GIF/screenshots
- [ ] Python bindings via pyo3 for core APIs
  - [ ] `pip`-installable wheel for macOS/Linux (x86_64/arm64)
  - [ ] Bindings: tokenize, stem, pos (rule-based), utils.stats
  - Acceptance: smoke tests in Python CI; README snippet
- [ ] Add more built-in corpora metadata and loaders
  - [ ] Metadata registry (name, license, source, size)
  - [ ] Plaintext/JSON line readers hardened; charset handling
  - Acceptance: loader tests across small sample dirs/files
- [ ] Add benchmarking suite (criterion) for tokenizer/stemmer/POS
  - [ ] Baseline benches + regression guardrails
  - [ ] Document target throughput on sample hardware
  - Acceptance: benches run locally; results captured in README

#### v0.2.0 Release criteria
- [ ] All Near-term tasks checked or deferred with rationale
- [ ] API stability: tokenization/stemming/POS/NER/Sentiment marked `#[doc(cfg(feature))]` as needed
- [ ] Documentation updated: new modules, examples, CLI usage, feature flags
- [ ] CI green: tests, feature-matrix, benches smoke
- [ ] Semver-compliant CHANGELOG with migration notes (if any)

### Mid-term (v0.3.x)
- [ ] Named Entity Recognition (statistical: CRF/HMM)
- [ ] Sentiment Analysis (ML-based; SVM/logreg with TF-IDF)
- [ ] Text Classification pipeline (vectorizers + classic ML)
- [ ] Embeddings support (Word2Vec/GloVe loader; simple SGNS training)
- [ ] Improve language detection fallback and heuristics
- [ ] Resource caching, checksum validation, retry/backoff
- [ ] Pluggable pipeline API (compose tokenize→stem→tag→features)
- [ ] Documentation website with mdBook
- [ ] CI: lint, tests, feature-matrix, security audit

### Long-term (v0.4+)
- [ ] Transformer interoperability (export/import tokenized data)
- [ ] Advanced NER (BiLSTM-CRF) with optional dependencies
- [ ] Semantic similarity (BM25, SBERT interop)
- [ ] Topic modeling (LDA) with ndarray
- [ ] Distributed corpus utilities (parallel readers/writers)
- [ ] Rule engine for linguistic patterns (like NLTK RegexpParser)
- [ ] Rule-based lemmatizer and dictionary-backed lemmatizer

### Documentation & Ecosystem
- [ ] Cookbook recipes for common tasks
- [ ] Example datasets and how-tos
- [ ] Contribution guide (coding style, tests, benchmarks)
- [ ] Issue labels and good-first-issue curation

### Already completed in v0.1.0
- [x] Tokenization (word/sentence/regex, n-grams)
- [x] Stemming (via rust-stemmers; basic Porter example)
- [x] POS tagging (rule-based baseline + heuristics)
- [x] Corpus management (docs, stats, search, save/load)
- [x] Utilities (normalization, cleaning, stats, similarity)
- [x] Language detection (whatlang)
- [x] Optional resource downloading behind `download-resources` feature flag 

## Roadmap

### ✅ Completed (v0.1.x)
**Core NLP Infrastructure**
- [x] **Tokenization**: Multiple strategies (word, sentence, regex) with Unicode support
- [x] **Stemming**: Porter, Snowball, and other algorithms
- [x] **POS Tagging**: Rule-based and HMM-based with Viterbi algorithm
- [x] **Corpus Management**: Multi-format support (plaintext, JSONL, CSV, TSV, XML)
- [x] **Text Utilities**: Normalization, cleaning, statistics, similarity measures
- [x] **Language Detection**: Automatic detection using whatlang
- [x] **Named Entity Recognition**: Rule-based baseline (PERSON, ORG, LOC, DATE)
- [x] **Sentiment Analysis**: Lexicon-based with negation handling
- [x] **Error Handling**: Comprehensive error types with thiserror
- [x] **Resource Management**: Optional download manager for NLP resources
- [x] **Model Serialization**: JSON/CBOR support for model persistence
- [x] **CLI Tool**: Command-line interface with subcommands
- [x] **Benchmarks**: Criterion-based performance benchmarks
- [x] **Python Bindings**: PyO3 integration for Python users
- [x] **Corpus Registry**: Metadata-driven corpus management with validation

### 🚧 In Progress (v0.2.x)
**Advanced NLP & Web Integration**
- [x] **WASM Target**: WebAssembly compilation for browser usage
  - [x] Core tokenization and text utilities in WASM
  - [x] Web demo with real-time text processing
  - [x] JavaScript/TypeScript bindings
  - [ ] Full NLP pipeline (stemming, POS, sentiment, NER)
- [ ] **Enhanced NER**: More sophisticated entity recognition
- [ ] **Enhanced NER**: More sophisticated entity recognition
  - [ ] CRF-based NER model
  - [ ] BERT-based fine-tuned models
  - [ ] Custom entity type support
- [ ] **Dependency Parsing**: Syntactic analysis
  - [ ] Transition-based parser
  - [ ] Graph-based parser
  - [ ] Dependency tree visualization
- [ ] **Vectorization**: Text representation
  - [ ] TF-IDF implementation
  - [ ] Word embeddings (Word2Vec, GloVe)
  - [ ] Document embeddings
- [ ] **Corpus Enhancement**: Advanced corpus features
  - [ ] Full XML/Parquet format support
  - [ ] Corpus preprocessing pipelines
  - [ ] Corpus versioning and diffing
- [ ] **Evaluation Framework**: Model assessment
  - [ ] Standard NLP metrics (BLEU, ROUGE, etc.)
  - [ ] Cross-validation utilities
  - [ ] Model comparison tools

### 🔮 Planned (v0.3.x)
**Machine Learning & Production Features**
- [ ] **Transformer Models**: Modern NLP capabilities
  - [ ] BERT/RoBERTa integration
  - [ ] DistilBERT for efficiency
  - [ ] Custom transformer fine-tuning
- [ ] **Multilingual Support**: Global language coverage
  - [ ] Multi-language tokenization
  - [ ] Cross-lingual embeddings
  - [ ] Language-specific models
- [ ] **Text Classification**: Supervised learning
  - [ ] Naive Bayes classifier
  - [ ] SVM classifier
  - [ ] Neural text classification
- [ ] **Topic Modeling**: Unsupervised learning
  - [ ] LDA implementation
  - [ ] NMF topic modeling
  - [ ] Topic visualization
- [ ] **Summarization**: Text compression
  - [ ] Extractive summarization
  - [ ] Abstractive summarization
  - [ ] Multi-document summarization

### 🌟 Future Vision (v0.4.x+)
**Enterprise & Research Features**
- [ ] **Web API Server**: Production deployment
  - [ ] RESTful API with OpenAPI specs
  - [ ] GraphQL interface
  - [ ] Authentication and rate limiting
- [ ] **Model Fine-tuning**: Custom model training
  - [ ] Transfer learning utilities
  - [ ] Hyperparameter optimization
  - [ ] Model versioning and A/B testing
- [ ] **Advanced Analytics**: Deep text insights
  - [ ] Discourse analysis
  - [ ] Stylometry and authorship attribution
  - [ ] Sentiment timeline analysis
- [ ] **Real-time Processing**: Streaming capabilities
  - [ ] Kafka/RabbitMQ integration
  - [ ] Real-time sentiment analysis
  - [ ] Live text classification
- [ ] **Research Tools**: Academic support
  - [ ] Reproducible experiment framework
  - [ ] Paper replication utilities
  - [ ] Benchmark datasets

### 📊 Current Status
- **Core Features**: 100% Complete ✅
- **Advanced Features**: 25% Complete 🚧 (WASM support implemented)
- **ML Integration**: 0% Complete 🔮
- **Production Ready**: 70% Complete (CLI, Python bindings, serialization, WASM)

### 🎯 Next Milestones
1. **v0.2.0** (Q1 2024): WASM support and web demo
2. **v0.2.1** (Q2 2024): Enhanced NER and dependency parsing
3. **v0.2.2** (Q2 2024): Vectorization and evaluation framework
4. **v0.3.0** (Q3 2024): Transformer integration and multilingual support 
