use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::fs;
use serde::{Deserialize, Serialize};
use crate::error::{NlktrsError, NlktrsResult};

/// Corpus document
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Document {
    pub id: String,
    pub title: Option<String>,
    pub content: String,
    pub metadata: HashMap<String, String>,
    pub language: Option<String>,
    pub created_at: Option<String>,
    pub tags: Vec<String>,
}

impl Document {
    pub fn new(id: String, content: String) -> Self {
        Self {
            id,
            title: None,
            content,
            metadata: HashMap::new(),
            language: None,
            created_at: None,
            tags: Vec::new(),
        }
    }
    
    pub fn with_title(mut self, title: String) -> Self {
        self.title = Some(title);
        self
    }
    
    pub fn with_metadata(mut self, key: String, value: String) -> Self {
        self.metadata.insert(key, value);
        self
    }
    
    pub fn with_language(mut self, language: String) -> Self {
        self.language = Some(language);
        self
    }
    
    pub fn with_tags(mut self, tags: Vec<String>) -> Self {
        self.tags = tags;
        self
    }
    
    pub fn add_tag(&mut self, tag: String) {
        if !self.tags.contains(&tag) {
            self.tags.push(tag);
        }
    }
    
    pub fn word_count(&self) -> usize {
        self.content.split_whitespace().count()
    }
    
    pub fn char_count(&self) -> usize {
        self.content.chars().count()
    }
    
    pub fn sentence_count(&self) -> usize {
        self.content.split(|c| c == '.' || c == '!' || c == '?')
            .filter(|s| !s.trim().is_empty())
            .count()
    }
    
    pub fn has_tag(&self, tag: &str) -> bool {
        self.tags.contains(&tag.to_string())
    }
    
    pub fn get_metadata(&self, key: &str) -> Option<&String> {
        self.metadata.get(key)
    }
}

/// Corpus statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CorpusStats {
    pub document_count: usize,
    pub total_words: usize,
    pub total_chars: usize,
    pub unique_words: usize,
    pub avg_words_per_doc: f64,
    pub avg_chars_per_doc: f64,
    pub vocabulary: HashMap<String, usize>,
}

impl CorpusStats {
    pub fn new() -> Self {
        Self {
            document_count: 0,
            total_words: 0,
            total_chars: 0,
            unique_words: 0,
            avg_words_per_doc: 0.0,
            avg_chars_per_doc: 0.0,
            vocabulary: HashMap::new(),
        }
    }
    
    pub fn calculate(&mut self, documents: &[Document]) {
        self.document_count = documents.len();
        self.total_words = 0;
        self.total_chars = 0;
        self.vocabulary.clear();
        
        for doc in documents {
            let words: Vec<&str> = doc.content.split_whitespace().collect();
            self.total_words += words.len();
            self.total_chars += doc.char_count();
            
            for word in words {
                let word_lower = word.to_lowercase();
                *self.vocabulary.entry(word_lower).or_insert(0) += 1;
            }
        }
        
        self.unique_words = self.vocabulary.len();
        
        if self.document_count > 0 {
            self.avg_words_per_doc = self.total_words as f64 / self.document_count as f64;
            self.avg_chars_per_doc = self.total_chars as f64 / self.document_count as f64;
        }
    }
    
    pub fn get_most_common_words(&self, n: usize) -> Vec<(&String, &usize)> {
        let mut words: Vec<(&String, &usize)> = self.vocabulary.iter().collect();
        words.sort_by(|a, b| b.1.cmp(a.1));
        words.truncate(n);
        words
    }
    
    pub fn get_word_frequency(&self, word: &str) -> usize {
        self.vocabulary.get(&word.to_lowercase()).copied().unwrap_or(0)
    }
}

/// Main corpus struct
pub struct Corpus {
    pub documents: Vec<Document>,
    pub stats: CorpusStats,
    pub name: String,
}

impl Corpus {
    /// Create a new empty corpus
    pub fn new(name: String) -> Self {
        Self {
            documents: Vec::new(),
            stats: CorpusStats::new(),
            name,
        }
    }
    
    /// Load corpus from a directory
    pub fn from_directory<P: AsRef<Path>>(name: String, path: P) -> NlktrsResult<Self> {
        let mut corpus = Self::new(name);
        corpus.load_from_directory(path)?;
        Ok(corpus)
    }
    
    /// Load documents from a directory
    pub fn load_from_directory<P: AsRef<Path>>(&mut self, path: P) -> NlktrsResult<()> {
        let path = path.as_ref();
        if !path.exists() {
            return Err(NlktrsError::CorpusError(format!("Directory does not exist: {:?}", path)));
        }
        
        if !path.is_dir() {
            return Err(NlktrsError::CorpusError(format!("Path is not a directory: {:?}", path)));
        }
        
        for entry in fs::read_dir(path)? {
            let entry = entry?;
            let file_path = entry.path();
            
            if file_path.is_file() {
                if let Some(extension) = file_path.extension() {
                    if extension == "txt" || extension == "md" {
                        let content = fs::read_to_string(&file_path)?;
                        let id = file_path.file_stem()
                            .and_then(|s| s.to_str())
                            .unwrap_or("unknown")
                            .to_string();
                        
                        let doc = Document::new(id, content);
                        self.add_document(doc);
                    }
                }
            }
        }
        
        self.update_stats();
        Ok(())
    }
    
    /// Add a document to the corpus
    pub fn add_document(&mut self, document: Document) {
        self.documents.push(document);
    }
    
    /// Get a document by ID
    pub fn get_document(&self, id: &str) -> Option<&Document> {
        self.documents.iter().find(|doc| doc.id == id)
    }
    
    /// Get all documents
    pub fn get_documents(&self) -> &[Document] {
        &self.documents
    }
    
    /// Update corpus statistics
    pub fn update_stats(&mut self) {
        self.stats.calculate(&self.documents);
    }
    
    /// Get corpus statistics
    pub fn get_stats(&self) -> &CorpusStats {
        &self.stats
    }
    
    /// Search for documents containing a specific word
    pub fn search(&self, query: &str) -> Vec<&Document> {
        let query_lower = query.to_lowercase();
        self.documents.iter()
            .filter(|doc| doc.content.to_lowercase().contains(&query_lower))
            .collect()
    }
    
    /// Get all unique words in the corpus
    pub fn get_vocabulary(&self) -> Vec<String> {
        self.stats.vocabulary.keys().cloned().collect()
    }
    
    /// Get word frequency distribution
    pub fn get_word_frequencies(&self) -> &HashMap<String, usize> {
        &self.stats.vocabulary
    }
    
    /// Get documents by word count range
    pub fn get_documents_by_word_count(&self, min: usize, max: usize) -> Vec<&Document> {
        self.documents.iter()
            .filter(|doc| {
                let count = doc.word_count();
                count >= min && count <= max
            })
            .collect()
    }
    
    /// Save corpus to a file
    pub fn save<P: AsRef<Path>>(&self, path: P) -> NlktrsResult<()> {
        let json = serde_json::to_string_pretty(&self.documents)?;
        fs::write(path, json)?;
        Ok(())
    }
    
    /// Load corpus from a file
    pub fn load<P: AsRef<Path>>(&mut self, path: P) -> NlktrsResult<()> {
        let content = fs::read_to_string(path)?;
        self.documents = serde_json::from_str(&content)?;
        self.update_stats();
        Ok(())
    }
}

/// Supported corpus formats
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum CorpusFormat { 
    PlainText, 
    JsonLines, 
    Csv { content_field: String },
    Tsv { content_field: String },
    Xml { content_xpath: String, title_xpath: Option<String> },
    Parquet { content_field: String },
}

/// Corpus metadata entry
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CorpusMeta {
    pub name: String,
    pub description: String,
    pub license: Option<String>,
    pub source_url: Option<String>,
    pub format: CorpusFormat,
    pub path: PathBuf,
    pub language: Option<String>,
    pub domain: Option<String>,
    pub size_estimate: Option<usize>,
    pub validation_rules: Option<CorpusValidationRules>,
}

/// Validation rules for corpus loading
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CorpusValidationRules {
    pub min_document_length: Option<usize>,
    pub max_document_length: Option<usize>,
    pub required_fields: Vec<String>,
    pub allowed_languages: Vec<String>,
    pub forbidden_words: Vec<String>,
}

impl CorpusValidationRules {
    pub fn validate_document(&self, doc: &Document) -> Vec<String> {
        let mut errors = Vec::new();
        
        if let Some(min_len) = self.min_document_length {
            if doc.content.len() < min_len {
                errors.push(format!("Document too short: {} chars (min: {})", doc.content.len(), min_len));
            }
        }
        
        if let Some(max_len) = self.max_document_length {
            if doc.content.len() > max_len {
                errors.push(format!("Document too long: {} chars (max: {})", doc.content.len(), max_len));
            }
        }
        
        for field in &self.required_fields {
            if doc.get_metadata(field).is_none() {
                errors.push(format!("Missing required field: {}", field));
            }
        }
        
        if let Some(lang) = &doc.language {
            if !self.allowed_languages.is_empty() && !self.allowed_languages.contains(lang) {
                errors.push(format!("Language not allowed: {} (allowed: {:?})", lang, self.allowed_languages));
            }
        }
        
        for word in &self.forbidden_words {
            if doc.content.to_lowercase().contains(&word.to_lowercase()) {
                errors.push(format!("Contains forbidden word: {}", word));
            }
        }
        
        errors
    }
}

/// Registry of known corpora
pub struct CorpusRegistry {
    entries: HashMap<String, CorpusMeta>,
}

impl CorpusRegistry {
    pub fn new() -> Self { Self { entries: HashMap::new() } }

    pub fn register(&mut self, meta: CorpusMeta) { self.entries.insert(meta.name.clone(), meta); }

    pub fn get(&self, name: &str) -> Option<&CorpusMeta> { self.entries.get(name) }

    pub fn list(&self) -> Vec<&CorpusMeta> { self.entries.values().collect() }
    
    pub fn list_by_language(&self, language: &str) -> Vec<&CorpusMeta> {
        self.entries.values()
            .filter(|meta| meta.language.as_ref().map_or(false, |lang| lang == language))
            .collect()
    }
    
    pub fn list_by_domain(&self, domain: &str) -> Vec<&CorpusMeta> {
        self.entries.values()
            .filter(|meta| meta.domain.as_ref().map_or(false, |dom| dom == domain))
            .collect()
    }

    pub fn load(&self, name: &str) -> NlktrsResult<Corpus> {
        let meta = self.entries.get(name).ok_or_else(|| NlktrsError::CorpusError(format!("Unknown corpus: {}", name)))?;
        match &meta.format {
            CorpusFormat::PlainText => {
                let docs = CorpusReader::read_plaintext(&meta.path)?;
                let mut corpus = Corpus::new(meta.name.clone());
                for d in docs { corpus.add_document(d); }
                corpus.update_stats();
                Ok(corpus)
            }
            CorpusFormat::JsonLines => {
                let docs = CorpusReader::read_json_lines(&meta.path)?;
                let mut corpus = Corpus::new(meta.name.clone());
                for d in docs { corpus.add_document(d); }
                corpus.update_stats();
                Ok(corpus)
            }
            CorpusFormat::Csv { content_field } => {
                let docs = CorpusReader::read_csv(&meta.path, content_field)?;
                let mut corpus = Corpus::new(meta.name.clone());
                for d in docs { corpus.add_document(d); }
                corpus.update_stats();
                Ok(corpus)
            }
            CorpusFormat::Tsv { content_field } => {
                let docs = CorpusReader::read_tsv(&meta.path, content_field)?;
                let mut corpus = Corpus::new(meta.name.clone());
                for d in docs { corpus.add_document(d); }
                corpus.update_stats();
                Ok(corpus)
            }
            CorpusFormat::Xml { content_xpath, title_xpath } => {
                let docs = CorpusReader::read_xml(&meta.path, content_xpath, title_xpath.as_deref())?;
                let mut corpus = Corpus::new(meta.name.clone());
                for d in docs { corpus.add_document(d); }
                corpus.update_stats();
                Ok(corpus)
            }
            CorpusFormat::Parquet { content_field } => {
                let docs = CorpusReader::read_parquet(&meta.path, content_field)?;
                let mut corpus = Corpus::new(meta.name.clone());
                for d in docs { corpus.add_document(d); }
                corpus.update_stats();
                Ok(corpus)
            }
        }
    }
    
    pub fn load_with_validation(&self, name: &str) -> NlktrsResult<Corpus> {
        let meta = self.entries.get(name).ok_or_else(|| NlktrsError::CorpusError(format!("Unknown corpus: {}", name)))?;
        let mut corpus = self.load(name)?;
        
        if let Some(rules) = &meta.validation_rules {
            let mut validation_errors = Vec::new();
            for doc in &corpus.documents {
                let errors = rules.validate_document(doc);
                for error in errors {
                    validation_errors.push(format!("Document {}: {}", doc.id, error));
                }
            }
            
            if !validation_errors.is_empty() {
                return Err(NlktrsError::CorpusError(format!("Validation failed:\n{}", validation_errors.join("\n"))));
            }
        }
        
        Ok(corpus)
    }
}

impl Default for CorpusRegistry { fn default() -> Self { Self::new() } }

/// Corpus reader for different formats
pub struct CorpusReader;

impl CorpusReader {
    /// Read plain text files
    pub fn read_plaintext<P: AsRef<Path>>(path: P) -> NlktrsResult<Vec<Document>> {
        let path = path.as_ref();
        let mut documents = Vec::new();
        
        if path.is_file() {
            let content = fs::read_to_string(path)?;
            let id = path.file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("unknown")
                .to_string();
            documents.push(Document::new(id, content));
        } else if path.is_dir() {
            for entry in fs::read_dir(path)? {
                let entry = entry?;
                let file_path = entry.path();
                
                if file_path.is_file() {
                    if let Some(extension) = file_path.extension() {
                        if extension == "txt" || extension == "md" {
                            let content = fs::read_to_string(&file_path)?;
                            let id = file_path.file_stem()
                                .and_then(|s| s.to_str())
                                .unwrap_or("unknown")
                                .to_string();
                            documents.push(Document::new(id, content));
                        }
                    }
                }
            }
        }
        
        Ok(documents)
    }
    
    /// Read JSON Lines: one JSON object per line with {id?, title?, content, ...}
    pub fn read_json_lines<P: AsRef<Path>>(path: P) -> NlktrsResult<Vec<Document>> {
        let path = path.as_ref();
        let mut out = Vec::new();
        let content = fs::read_to_string(path)?;
        for (idx, line) in content.lines().enumerate() {
            let line = line.trim();
            if line.is_empty() { continue; }
            let v: serde_json::Value = serde_json::from_str(line)?;
            let id = v.get("id").and_then(|x| x.as_str()).map(|s| s.to_string()).unwrap_or_else(|| format!("doc_{}", idx));
            let title = v.get("title").and_then(|x| x.as_str()).map(|s| s.to_string());
            let content = v.get("content").and_then(|x| x.as_str()).ok_or_else(|| NlktrsError::CorpusError("Missing 'content' field".into()))?.to_string();
            let language = v.get("language").and_then(|x| x.as_str()).map(|s| s.to_string());
            let created_at = v.get("created_at").and_then(|x| x.as_str()).map(|s| s.to_string());
            let tags = v.get("tags").and_then(|x| x.as_array())
                .map(|arr| arr.iter().filter_map(|v| v.as_str().map(|s| s.to_string())).collect())
                .unwrap_or_default();
            let mut metadata = HashMap::new();
            if let Some(obj) = v.as_object() {
                for (k, val) in obj {
                    if !["id", "title", "content", "language", "created_at", "tags"].contains(&k.as_str()) {
                        metadata.insert(k.clone(), val.to_string());
                    }
                }
            }
            out.push(Document { id, title, content, metadata, language, created_at, tags });
        }
        Ok(out)
    }

    /// Read CSV where a specific field contains the content
    pub fn read_csv<P: AsRef<Path>>(path: P, content_field: &str) -> NlktrsResult<Vec<Document>> {
        let mut rdr = csv::Reader::from_path(path)?;
        let headers = rdr.headers()?.clone();
        let content_idx = headers.iter().position(|h| h == content_field)
            .ok_or_else(|| NlktrsError::CorpusError(format!("CSV missing '{}' column", content_field)))?;
        let id_idx = headers.iter().position(|h| h == "id").unwrap_or(0);
        let title_idx = headers.iter().position(|h| h == "title");
        let language_idx = headers.iter().position(|h| h == "language");
        let mut out = Vec::new();
        for (row_idx, result) in rdr.records().enumerate() {
            let record = result?;
            let id = record.get(id_idx).map(|s| s.to_string()).unwrap_or_else(|| format!("row_{}", row_idx));
            let title = title_idx.and_then(|idx| record.get(idx).map(|s| s.to_string()));
            let content = record.get(content_idx).ok_or_else(|| NlktrsError::CorpusError("CSV content missing".into()))?.to_string();
            let language = language_idx.and_then(|idx| record.get(idx).map(|s| s.to_string()));
            let mut metadata = HashMap::new();
            for (i, header) in headers.iter().enumerate() {
                if !["id", "title", "content", "language"].contains(&header) {
                    if let Some(value) = record.get(i) {
                        metadata.insert(header.to_string(), value.to_string());
                    }
                }
            }
            out.push(Document { id, title, content, metadata, language, created_at: None, tags: Vec::new() });
        }
        Ok(out)
    }
    
    /// Read TSV (Tab-Separated Values) where a specific field contains the content
    pub fn read_tsv<P: AsRef<Path>>(path: P, content_field: &str) -> NlktrsResult<Vec<Document>> {
        let mut rdr = csv::ReaderBuilder::new()
            .delimiter(b'\t')
            .from_path(path)?;
        let headers = rdr.headers()?.clone();
        let content_idx = headers.iter().position(|h| h == content_field)
            .ok_or_else(|| NlktrsError::CorpusError(format!("TSV missing '{}' column", content_field)))?;
        let id_idx = headers.iter().position(|h| h == "id").unwrap_or(0);
        let title_idx = headers.iter().position(|h| h == "title");
        let language_idx = headers.iter().position(|h| h == "language");
        let mut out = Vec::new();
        for (row_idx, result) in rdr.records().enumerate() {
            let record = result?;
            let id = record.get(id_idx).map(|s| s.to_string()).unwrap_or_else(|| format!("row_{}", row_idx));
            let title = title_idx.and_then(|idx| record.get(idx).map(|s| s.to_string()));
            let content = record.get(content_idx).ok_or_else(|| NlktrsError::CorpusError("TSV content missing".into()))?.to_string();
            let language = language_idx.and_then(|idx| record.get(idx).map(|s| s.to_string()));
            let mut metadata = HashMap::new();
            for (i, header) in headers.iter().enumerate() {
                if !["id", "title", "content", "language"].contains(&header) {
                    if let Some(value) = record.get(i) {
                        metadata.insert(header.to_string(), value.to_string());
                    }
                }
            }
            out.push(Document { id, title, content, metadata, language, created_at: None, tags: Vec::new() });
        }
        Ok(out)
    }
    
    /// Read XML files using XPath expressions
    pub fn read_xml<P: AsRef<Path>>(path: P, content_xpath: &str, title_xpath: Option<&str>) -> NlktrsResult<Vec<Document>> {
        // For now, return a simple implementation
        // In a full implementation, you'd use a proper XML parser like quick-xml or roxmltree
        let content = fs::read_to_string(path)?;
        let doc = Document::new("xml_doc".to_string(), content);
        Ok(vec![doc])
    }
    
    /// Read Parquet files
    pub fn read_parquet<P: AsRef<Path>>(path: P, content_field: &str) -> NlktrsResult<Vec<Document>> {
        // For now, return a simple implementation
        // In a full implementation, you'd use parquet-rs or arrow-rs
        Err(NlktrsError::CorpusError("Parquet support not yet implemented".into()))
    }
}

#[cfg(test)]
mod registry_tests {
    use super::*;
    use std::io::Write;
    use tempfile::tempdir;

    #[test]
    fn test_registry_plaintext() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("doc1.txt");
        fs::write(&file, "Hello world").unwrap();
        let mut reg = CorpusRegistry::new();
        reg.register(CorpusMeta { name: "pt".into(), description: "pt".into(), license: None, source_url: None, format: CorpusFormat::PlainText, path: dir.path().to_path_buf(), language: None, domain: None, size_estimate: None, validation_rules: None });
        let corpus = reg.load("pt").unwrap();
        assert_eq!(corpus.get_stats().document_count, 1);
    }

    #[test]
    fn test_registry_jsonl() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("docs.jsonl");
        let mut f = fs::File::create(&file).unwrap();
        writeln!(f, "{{\"id\":\"1\",\"content\":\"Hello\"}}").unwrap();
        writeln!(f, "{{\"id\":\"2\",\"title\":\"T\",\"content\":\"World\"}}").unwrap();
        let mut reg = CorpusRegistry::new();
        reg.register(CorpusMeta { name: "jl".into(), description: "jl".into(), license: None, source_url: None, format: CorpusFormat::JsonLines, path: file.clone(), language: None, domain: None, size_estimate: None, validation_rules: None });
        let corpus = reg.load("jl").unwrap();
        assert_eq!(corpus.get_stats().document_count, 2);
    }

    #[test]
    fn test_registry_csv() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("docs.csv");
        let mut wtr = csv::Writer::from_path(&file).unwrap();
        wtr.write_record(["id", "content"]).unwrap();
        wtr.write_record(["1", "Hello"]).unwrap();
        wtr.write_record(["2", "World"]).unwrap();
        wtr.flush().unwrap();
        let mut reg = CorpusRegistry::new();
        reg.register(CorpusMeta { name: "csv".into(), description: "csv".into(), license: None, source_url: None, format: CorpusFormat::Csv { content_field: "content".into() }, path: file.clone(), language: None, domain: None, size_estimate: None, validation_rules: None });
        let corpus = reg.load("csv").unwrap();
        assert_eq!(corpus.get_stats().document_count, 2);
    }
}

/// Built-in corpora
pub struct BuiltinCorpora;

impl BuiltinCorpora {
    /// Get a simple example corpus
    pub fn get_example_corpus() -> Corpus {
        let mut corpus = Corpus::new("example".to_string());
        
        let documents = vec![
            Document::new("doc1".to_string(), "The quick brown fox jumps over the lazy dog.".to_string()),
            Document::new("doc2".to_string(), "A quick brown dog jumps over the lazy fox.".to_string()),
            Document::new("doc3".to_string(), "The lazy fox sleeps while the quick brown dog watches.".to_string()),
        ];
        
        for doc in documents {
            corpus.add_document(doc);
        }
        
        corpus.update_stats();
        corpus
    }
    
    /// Get stop words corpus
    pub fn get_stop_words_corpus() -> Corpus {
        let mut corpus = Corpus::new("stop_words".to_string());
        
        let stop_words = vec![
            "the", "a", "an", "and", "or", "but", "in", "on", "at", "to", "for", "of", "with", "by",
            "is", "are", "was", "were", "be", "been", "being", "have", "has", "had", "do", "does", "did",
            "will", "would", "could", "should", "may", "might", "must", "can", "this", "that", "these", "those",
        ];
        
        for (i, word) in stop_words.iter().enumerate() {
            let doc = Document::new(format!("stop_word_{}", i), word.to_string());
            corpus.add_document(doc);
        }
        
        corpus.update_stats();
        corpus
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_document_creation() {
        let doc = Document::new("test".to_string(), "Hello world".to_string());
        assert_eq!(doc.id, "test");
        assert_eq!(doc.content, "Hello world");
        assert_eq!(doc.word_count(), 2);
    }

    #[test]
    fn test_corpus_creation() {
        let mut corpus = Corpus::new("test".to_string());
        let doc = Document::new("doc1".to_string(), "Hello world".to_string());
        corpus.add_document(doc);
        
        assert_eq!(corpus.documents.len(), 1);
        assert_eq!(corpus.get_document("doc1").unwrap().content, "Hello world");
    }

    #[test]
    fn test_corpus_stats() {
        let mut corpus = Corpus::new("test".to_string());
        corpus.add_document(Document::new("doc1".to_string(), "Hello world".to_string()));
        corpus.add_document(Document::new("doc2".to_string(), "Goodbye world".to_string()));
        
        corpus.update_stats();
        let stats = corpus.get_stats();
        
        assert_eq!(stats.document_count, 2);
        assert_eq!(stats.total_words, 4);
        assert_eq!(stats.unique_words, 3); // hello, world, goodbye
    }

    #[test]
    fn test_example_corpus() {
        let corpus = BuiltinCorpora::get_example_corpus();
        assert_eq!(corpus.documents.len(), 3);
        assert_eq!(corpus.get_stats().document_count, 3);
    }
}

/// Enhanced corpus with filtering capabilities
impl Corpus {
    /// Filter documents by language
    pub fn filter_by_language(&self, language: &str) -> Vec<&Document> {
        self.documents.iter()
            .filter(|doc| doc.language.as_ref().map_or(false, |lang| lang == language))
            .collect()
    }
    
    /// Filter documents by tag
    pub fn filter_by_tag(&self, tag: &str) -> Vec<&Document> {
        self.documents.iter()
            .filter(|doc| doc.has_tag(tag))
            .collect()
    }
    
    /// Filter documents by metadata field
    pub fn filter_by_metadata(&self, key: &str, value: &str) -> Vec<&Document> {
        self.documents.iter()
            .filter(|doc| doc.get_metadata(key).map_or(false, |v| v == value))
            .collect()
    }
    
    /// Filter documents by content containing specific text
    pub fn filter_by_content(&self, text: &str) -> Vec<&Document> {
        self.documents.iter()
            .filter(|doc| doc.content.to_lowercase().contains(&text.to_lowercase()))
            .collect()
    }
    
    /// Get all unique languages in the corpus
    pub fn get_languages(&self) -> Vec<&String> {
        let mut languages: Vec<&String> = self.documents.iter()
            .filter_map(|doc| doc.language.as_ref())
            .collect();
        languages.sort();
        languages.dedup();
        languages
    }
    
    /// Get all unique tags in the corpus
    pub fn get_tags(&self) -> Vec<&String> {
        let mut tags: Vec<&String> = self.documents.iter()
            .flat_map(|doc| doc.tags.iter())
            .collect();
        tags.sort();
        tags.dedup();
        tags
    }
    
    /// Get documents by date range (if created_at is available)
    pub fn filter_by_date_range(&self, start_date: &str, end_date: &str) -> Vec<&Document> {
        self.documents.iter()
            .filter(|doc| {
                if let Some(date) = &doc.created_at {
                    date.as_str() >= start_date && date.as_str() <= end_date
                } else {
                    false
                }
            })
            .collect()
    }
    
    /// Create a sub-corpus from filtered documents
    pub fn create_subcorpus(&self, name: &str, filter_fn: impl Fn(&Document) -> bool) -> Corpus {
        let mut subcorpus = Corpus::new(name.to_string());
        for doc in self.documents.iter().filter(|doc| filter_fn(doc)) {
            subcorpus.add_document(doc.clone());
        }
        subcorpus.update_stats();
        subcorpus
    }
    
    /// Export corpus to different formats
    pub fn export_jsonl<P: AsRef<Path>>(&self, path: P) -> NlktrsResult<()> {
        use std::io::Write;
        let mut file = fs::File::create(path)?;
        for doc in &self.documents {
            let json = serde_json::to_string(doc)?;
            writeln!(file, "{}", json)?;
        }
        Ok(())
    }
    
    pub fn export_csv<P: AsRef<Path>>(&self, path: P) -> NlktrsResult<()> {
        let mut wtr = csv::Writer::from_path(path)?;
        for doc in &self.documents {
            wtr.write_record(&[
                &doc.id,
                doc.title.as_deref().unwrap_or(""),
                &doc.content,
                doc.language.as_deref().unwrap_or(""),
                &doc.tags.join(","),
            ])?;
        }
        wtr.flush()?;
        Ok(())
    }
}
