use pyo3::prelude::*;
use pyo3::exceptions::PyValueError;
use pyo3::types::PyModule;
use crate::*;

#[pyclass]
struct PyTokenizer {}

#[pymethods]
impl PyTokenizer {
    #[new]
    fn new() -> Self { Self {} }

    fn tokenize(&self, text: &str) -> Vec<String> {
        Tokenizer::new().tokenize(text)
    }
}

#[pyclass]
struct PyStemmer { inner: Stemmer }

#[pymethods]
impl PyStemmer {
    #[new]
    fn new(language: &str) -> PyResult<Self> {
        Stemmer::new(language).map(|inner| Self { inner }).map_err(|e| PyValueError::new_err(format!("{}", e)))
    }

    fn stem(&self, word: &str) -> String { self.inner.stem(word) }
}

#[pyclass]
struct PyPOSTagger {}

#[pymethods]
impl PyPOSTagger {
    #[new]
    fn new() -> Self { Self {} }

    fn tag(&self, text: &str) -> Vec<(String, String)> {
        let tok = Tokenizer::new();
        let words = tok.tokenize(text);
        let tagger = POSTagger::new();
        tagger.tag_sentence(&words).into_iter().map(|tw| (tw.word, tw.tag.to_string().to_string())).collect()
    }
}

#[pyclass]
struct PySentiment {}

#[pymethods]
impl PySentiment {
    #[new]
    fn new() -> Self { Self {} }

    fn analyze(&self, text: &str) -> (f64, String) {
        let sa = SentimentAnalyzer::new();
        let res = sa.analyze(text);
        let label = match res.label { SentimentLabel::Positive => "positive", SentimentLabel::Negative => "negative", SentimentLabel::Neutral => "neutral" };
        (res.score, label.to_string())
    }
}

#[pyclass]
struct PyNER {}

#[pymethods]
impl PyNER {
    #[new]
    fn new() -> Self { Self {} }

    fn tag(&self, text: &str) -> Vec<(String, String, usize, usize)> {
        let ner = NERTagger::new();
        ner.tag(text).into_iter().map(|s| {
            let label = match s.entity_type { EntityType::Person => "PERSON", EntityType::Organization => "ORG", EntityType::Location => "LOC", EntityType::Date => "DATE" };
            (s.text, label.to_string(), s.start, s.end)
        }).collect()
    }
}

#[pymodule]
fn nlktrs_py(_py: Python<'_>, m: &Bound<PyModule>) -> PyResult<()> {
    m.add_class::<PyTokenizer>()?;
    m.add_class::<PyStemmer>()?;
    m.add_class::<PyPOSTagger>()?;
    m.add_class::<PySentiment>()?;
    m.add_class::<PyNER>()?;
    Ok(())
}
