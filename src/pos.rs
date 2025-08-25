use std::collections::HashMap;
use crate::error::{NlktrsError, NlktrsResult};
use std::collections::HashSet;
use serde::{Serialize, Deserialize};

/// Part-of-speech tags
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum POSTag {
    // Major parts of speech
    Noun,
    Verb,
    Adjective,
    Adverb,
    Pronoun,
    Determiner,
    Preposition,
    Conjunction,
    Interjection,
    
    // Specific tags
    ProperNoun,
    CommonNoun,
    ModalVerb,
    AuxiliaryVerb,
    PastTenseVerb,
    PresentTenseVerb,
    FutureTenseVerb,
    Gerund,
    Participle,
    
    // Punctuation and symbols
    Punctuation,
    Symbol,
    Number,
    
    // Unknown
    Unknown,
}

impl POSTag {
    pub fn to_string(&self) -> &'static str {
        match self {
            POSTag::Noun => "NN",
            POSTag::Verb => "VB",
            POSTag::Adjective => "JJ",
            POSTag::Adverb => "RB",
            POSTag::Pronoun => "PRP",
            POSTag::Determiner => "DT",
            POSTag::Preposition => "IN",
            POSTag::Conjunction => "CC",
            POSTag::Interjection => "UH",
            POSTag::ProperNoun => "NNP",
            POSTag::CommonNoun => "NN",
            POSTag::ModalVerb => "MD",
            POSTag::AuxiliaryVerb => "VBZ",
            POSTag::PastTenseVerb => "VBD",
            POSTag::PresentTenseVerb => "VBZ",
            POSTag::FutureTenseVerb => "VB",
            POSTag::Gerund => "VBG",
            POSTag::Participle => "VBN",
            POSTag::Punctuation => ".",
            POSTag::Symbol => "SYM",
            POSTag::Number => "CD",
            POSTag::Unknown => "UNK",
        }
    }
    
    pub fn from_string(s: &str) -> Self {
        match s.to_uppercase().as_str() {
            "NN" | "NOUN" => POSTag::Noun,
            "VB" | "VERB" => POSTag::Verb,
            "JJ" | "ADJ" | "ADJECTIVE" => POSTag::Adjective,
            "RB" | "ADV" | "ADVERB" => POSTag::Adverb,
            "PRP" | "PRONOUN" => POSTag::Pronoun,
            "DT" | "DETERMINER" => POSTag::Determiner,
            "IN" | "PREP" | "PREPOSITION" => POSTag::Preposition,
            "CC" | "CONJ" | "CONJUNCTION" => POSTag::Conjunction,
            "UH" | "INTERJ" | "INTERJECTION" => POSTag::Interjection,
            "NNP" | "PROPER_NOUN" => POSTag::ProperNoun,
            "MD" | "MODAL" => POSTag::ModalVerb,
            "VBZ" | "AUX" => POSTag::AuxiliaryVerb,
            "VBD" | "PAST" => POSTag::PastTenseVerb,
            "VBG" | "GERUND" => POSTag::Gerund,
            "VBN" | "PARTICIPLE" => POSTag::Participle,
            "." | "PUNCT" => POSTag::Punctuation,
            "SYM" | "SYMBOL" => POSTag::Symbol,
            "CD" | "NUMBER" => POSTag::Number,
            _ => POSTag::Unknown,
        }
    }
}

/// Tagged word with its part-of-speech
#[derive(Debug, Clone)]
pub struct TaggedWord {
    pub word: String,
    pub tag: POSTag,
    pub confidence: f64,
}

impl TaggedWord {
    pub fn new(word: String, tag: POSTag) -> Self {
        Self {
            word,
            tag,
            confidence: 1.0,
        }
    }
    
    pub fn with_confidence(word: String, tag: POSTag, confidence: f64) -> Self {
        Self {
            word,
            tag,
            confidence,
        }
    }
}

/// Part-of-speech tagger
pub struct POSTagger {
    word_tag_frequencies: HashMap<String, HashMap<POSTag, usize>>,
    tag_transitions: HashMap<POSTag, HashMap<POSTag, usize>>,
    suffix_rules: HashMap<String, POSTag>,
}

impl POSTagger {
    /// Create a new POS tagger
    pub fn new() -> Self {
        let mut tagger = Self {
            word_tag_frequencies: HashMap::new(),
            tag_transitions: HashMap::new(),
            suffix_rules: HashMap::new(),
        };
        
        // Initialize with some basic suffix rules
        tagger.initialize_suffix_rules();
        tagger
    }
    
    /// Initialize suffix-based rules for unknown words
    fn initialize_suffix_rules(&mut self) {
        // Common English suffixes and their likely POS tags
        let suffix_rules = vec![
            ("ing", POSTag::Gerund),
            ("ed", POSTag::PastTenseVerb),
            ("er", POSTag::Adjective),
            ("est", POSTag::Adjective),
            ("ly", POSTag::Adverb),
            ("tion", POSTag::Noun),
            ("sion", POSTag::Noun),
            ("ness", POSTag::Noun),
            ("ment", POSTag::Noun),
            ("ful", POSTag::Adjective),
            ("less", POSTag::Adjective),
            ("able", POSTag::Adjective),
            ("ible", POSTag::Adjective),
            ("ize", POSTag::Verb),
            ("ise", POSTag::Verb),
            ("ify", POSTag::Verb),
            ("ate", POSTag::Verb),
        ];
        
        for (suffix, tag) in suffix_rules {
            self.suffix_rules.insert(suffix.to_string(), tag);
        }
    }
    
    /// Train the tagger with tagged data
    pub fn train(&mut self, tagged_sentences: &[Vec<TaggedWord>]) {
        for sentence in tagged_sentences {
            // Count word-tag frequencies
            for tagged_word in sentence {
                let entry = self.word_tag_frequencies
                    .entry(tagged_word.word.clone())
                    .or_insert_with(HashMap::new);
                *entry.entry(tagged_word.tag.clone()).or_insert(0) += 1;
            }
            
            // Count tag transitions
            for window in sentence.windows(2) {
                let prev_tag = &window[0].tag;
                let curr_tag = &window[1].tag;
                
                let entry = self.tag_transitions
                    .entry(prev_tag.clone())
                    .or_insert_with(HashMap::new);
                *entry.entry(curr_tag.clone()).or_insert(0) += 1;
            }
        }
    }
    
    /// Tag a single word
    pub fn tag_word(&self, word: &str) -> POSTag {
        // Check if we have seen this word before
        if let Some(tag_freqs) = self.word_tag_frequencies.get(word) {
            if let Some((most_common_tag, _)) = tag_freqs.iter()
                .max_by_key(|(_, &count)| count) {
                return most_common_tag.clone();
            }
        }
        
        // Use suffix rules for unknown words
        self.guess_tag_by_suffix(word)
    }
    
    /// Guess tag based on word suffixes
    fn guess_tag_by_suffix(&self, word: &str) -> POSTag {
        let word_lower = word.to_lowercase();
        
        // Check for common suffixes
        for (suffix, tag) in &self.suffix_rules {
            if word_lower.ends_with(suffix) {
                return tag.clone();
            }
        }
        
        // Additional heuristics
        if word_lower.ends_with('s') && word_lower.len() > 3 {
            // Likely a plural noun
            return POSTag::Noun;
        }
        
        if word_lower.chars().all(|c| c.is_numeric()) {
            return POSTag::Number;
        }
        
        if word.chars().any(|c| c.is_uppercase()) && word.len() > 1 {
            // Capitalized word, likely proper noun
            return POSTag::ProperNoun;
        }
        
        // Default to noun for unknown words
        POSTag::Noun
    }
    
    /// Tag a sentence using Viterbi algorithm (simplified)
    pub fn tag_sentence(&self, words: &[String]) -> Vec<TaggedWord> {
        let mut tagged_words = Vec::new();
        
        for word in words {
            let tag = self.tag_word(word);
            tagged_words.push(TaggedWord::new(word.clone(), tag));
        }
        
        tagged_words
    }
    
    /// Tag text (tokenizes first, then tags)
    pub fn tag_text(&self, text: &str) -> Vec<TaggedWord> {
        use crate::tokenize::Tokenizer;
        
        let tokenizer = Tokenizer::new();
        let tokens = tokenizer.tokenize(text);
        self.tag_sentence(&tokens)
    }
    
    /// Get the most likely tag for a word
    pub fn get_most_likely_tag(&self, word: &str) -> Option<POSTag> {
        self.word_tag_frequencies.get(word)
            .and_then(|tag_freqs| {
                tag_freqs.iter()
                    .max_by_key(|(_, &count)| count)
                    .map(|(tag, _)| tag.clone())
            })
    }
    
    /// Get all possible tags for a word
    pub fn get_possible_tags(&self, word: &str) -> Vec<POSTag> {
        self.word_tag_frequencies.get(word)
            .map(|tag_freqs| tag_freqs.keys().cloned().collect())
            .unwrap_or_else(|| vec![self.guess_tag_by_suffix(word)])
    }
}

/// Rule-based POS tagger
pub struct RuleBasedPOSTagger {
    rules: Vec<POSTaggingRule>,
}

impl RuleBasedPOSTagger {
    pub fn new() -> Self {
        let mut tagger = Self {
            rules: Vec::new(),
        };
        tagger.initialize_rules();
        tagger
    }
    
    fn initialize_rules(&mut self) {
        // Add some basic rules
        self.rules.push(POSTaggingRule::new(
            "ends_with_ing",
            |word| word.to_lowercase().ends_with("ing"),
            POSTag::Gerund,
        ));
        
        self.rules.push(POSTaggingRule::new(
            "ends_with_ed",
            |word| word.to_lowercase().ends_with("ed"),
            POSTag::PastTenseVerb,
        ));
        
        self.rules.push(POSTaggingRule::new(
            "ends_with_ly",
            |word| word.to_lowercase().ends_with("ly"),
            POSTag::Adverb,
        ));
        
        self.rules.push(POSTaggingRule::new(
            "is_number",
            |word| word.chars().all(|c| c.is_numeric()),
            POSTag::Number,
        ));
        
        self.rules.push(POSTaggingRule::new(
            "is_capitalized",
            |word| word.chars().next().map(|c| c.is_uppercase()).unwrap_or(false),
            POSTag::ProperNoun,
        ));
    }
    
    pub fn tag_word(&self, word: &str) -> POSTag {
        for rule in &self.rules {
            if rule.matches(word) {
                return rule.tag.clone();
            }
        }
        
        // Default to noun
        POSTag::Noun
    }
    
    pub fn tag_sentence(&self, words: &[String]) -> Vec<TaggedWord> {
        words.iter()
            .map(|word| TaggedWord::new(word.clone(), self.tag_word(word)))
            .collect()
    }
}

/// A rule for POS tagging
struct POSTaggingRule {
    name: String,
    condition: Box<dyn Fn(&str) -> bool>,
    tag: POSTag,
}

impl POSTaggingRule {
    fn new<F>(name: &str, condition: F, tag: POSTag) -> Self
    where
        F: Fn(&str) -> bool + 'static,
    {
        Self {
            name: name.to_string(),
            condition: Box::new(condition),
            tag,
        }
    }
    
    fn matches(&self, word: &str) -> bool {
        (self.condition)(word)
    }
}

impl Default for POSTagger {
    fn default() -> Self {
        Self::new()
    }
}

// HMM-based POS tagger

pub struct HMMPOSTagger {
    tags: Vec<POSTag>,
    vocabulary: HashSet<String>,
    // Counts
    start_tag_counts: HashMap<POSTag, usize>,
    transition_counts: HashMap<(POSTag, POSTag), usize>,
    emission_counts: HashMap<(POSTag, String), usize>,
    tag_counts: HashMap<POSTag, usize>,
    k_smooth: f64,
}

impl HMMPOSTagger {
    pub fn new() -> Self {
        Self {
            tags: vec![
                POSTag::Noun, POSTag::Verb, POSTag::Adjective, POSTag::Adverb, POSTag::Pronoun,
                POSTag::Determiner, POSTag::Preposition, POSTag::Conjunction, POSTag::Interjection,
                POSTag::ProperNoun, POSTag::CommonNoun, POSTag::ModalVerb, POSTag::AuxiliaryVerb,
                POSTag::PastTenseVerb, POSTag::PresentTenseVerb, POSTag::FutureTenseVerb, POSTag::Gerund,
                POSTag::Participle, POSTag::Number, POSTag::Punctuation,
            ],
            vocabulary: HashSet::new(),
            start_tag_counts: HashMap::new(),
            transition_counts: HashMap::new(),
            emission_counts: HashMap::new(),
            tag_counts: HashMap::new(),
            k_smooth: 1.0,
        }
    }

    pub fn with_k_smoothing(mut self, k: f64) -> Self { self.k_smooth = k; self }

    pub fn train(&mut self, tagged_sentences: &[Vec<TaggedWord>]) {
        for sentence in tagged_sentences {
            if sentence.is_empty() { continue; }
            // start tag
            *self.start_tag_counts.entry(sentence[0].tag.clone()).or_insert(0) += 1;
            for (i, tw) in sentence.iter().enumerate() {
                *self.tag_counts.entry(tw.tag.clone()).or_insert(0) += 1;
                let w = tw.word.to_lowercase();
                self.vocabulary.insert(w.clone());
                *self.emission_counts.entry((tw.tag.clone(), w)).or_insert(0) += 1;
                if i + 1 < sentence.len() {
                    let next_tag = sentence[i+1].tag.clone();
                    *self.transition_counts.entry((tw.tag.clone(), next_tag)).or_insert(0) += 1;
                }
            }
        }
    }

    fn start_log_prob(&self, tag: &POSTag, total_sentences: usize) -> f64 {
        let k = self.k_smooth;
        let count = *self.start_tag_counts.get(tag).unwrap_or(&0) as f64;
        ((count + k) / (total_sentences as f64 + k * self.tags.len() as f64)).ln()
    }

    fn transition_log_prob(&self, from: &POSTag, to: &POSTag) -> f64 {
        let k = self.k_smooth;
        let denom = *self.tag_counts.get(from).unwrap_or(&0) as f64;
        let num = *self.transition_counts.get(&(from.clone(), to.clone())).unwrap_or(&0) as f64;
        ((num + k) / (denom + k * self.tags.len() as f64)).ln()
    }

    fn emission_log_prob(&self, tag: &POSTag, word: &str) -> f64 {
        let k = self.k_smooth;
        let denom = *self.tag_counts.get(tag).unwrap_or(&0) as f64;
        let num = *self.emission_counts.get(&(tag.clone(), word.to_lowercase())).unwrap_or(&0) as f64;
        let v = self.vocabulary.len().max(1) as f64;
        ((num + k) / (denom + k * v)).ln()
    }

    pub fn tag_sentence(&self, words: &[String]) -> Vec<TaggedWord> {
        if words.is_empty() { return vec![]; }
        let n = words.len();
        let m = self.tags.len();
        let total_sentences = self.start_tag_counts.values().sum::<usize>().max(1);
        // Viterbi tables
        let mut v = vec![vec![f64::NEG_INFINITY; m]; n];
        let mut back = vec![vec![0usize; m]; n];

        // init
        for (j, tag) in self.tags.iter().enumerate() {
            v[0][j] = self.start_log_prob(tag, total_sentences)
                + self.emission_log_prob(tag, &words[0]);
        }
        // recursion
        for t in 1..n {
            for (j, tag_j) in self.tags.iter().enumerate() {
                let emit = self.emission_log_prob(tag_j, &words[t]);
                let mut best = f64::NEG_INFINITY;
                let mut arg = 0usize;
                for (i_idx, tag_i) in self.tags.iter().enumerate() {
                    let cand = v[t-1][i_idx] + self.transition_log_prob(tag_i, tag_j) + emit;
                    if cand > best { best = cand; arg = i_idx; }
                }
                v[t][j] = best;
                back[t][j] = arg;
            }
        }
        // termination
        let mut best_last = 0usize;
        let mut best_score = f64::NEG_INFINITY;
        for j in 0..m { if v[n-1][j] > best_score { best_score = v[n-1][j]; best_last = j; } }
        // backtrack
        let mut path = vec![best_last; n];
        for t in (1..n).rev() { path[t-1] = back[t][path[t]]; }

        words.iter().enumerate().map(|(i, w)| {
            TaggedWord::new(w.clone(), self.tags[path[i]].clone())
        }).collect()
    }
}

impl Default for HMMPOSTagger { fn default() -> Self { Self::new() } }

#[derive(Serialize, Deserialize)]
struct HMMModelSerde {
    tags: Vec<String>,
    vocabulary: Vec<String>,
    start_tag_counts: Vec<(String, usize)>,
    transition_counts: Vec<((String, String), usize)>,
    emission_counts: Vec<((String, String), usize)>,
    tag_counts: Vec<(String, usize)>,
    k_smooth: f64,
}

impl HMMPOSTagger {
    pub fn to_json(&self) -> anyhow::Result<String> {
        let model = self.to_serde_model();
        Ok(serde_json::to_string_pretty(&model)?)
    }

    pub fn to_cbor(&self) -> anyhow::Result<Vec<u8>> {
        let model = self.to_serde_model();
        Ok(serde_cbor::to_vec(&model)?)
    }

    pub fn from_json(s: &str) -> anyhow::Result<Self> {
        let model: HMMModelSerde = serde_json::from_str(s)?;
        Ok(Self::from_serde_model(model))
    }

    pub fn from_cbor(bytes: &[u8]) -> anyhow::Result<Self> {
        let model: HMMModelSerde = serde_cbor::from_slice(bytes)?;
        Ok(Self::from_serde_model(model))
    }

    fn to_serde_model(&self) -> HMMModelSerde {
        HMMModelSerde {
            tags: self.tags.iter().map(|t| t.to_string().to_string()).collect(),
            vocabulary: self.vocabulary.iter().cloned().collect(),
            start_tag_counts: self.start_tag_counts.iter().map(|(k,v)| (k.to_string().to_string(), *v)).collect(),
            transition_counts: self.transition_counts.iter().map(|((a,b),v)| ((a.to_string().to_string(), b.to_string().to_string()), *v)).collect(),
            emission_counts: self.emission_counts.iter().map(|((t,w),v)| ((t.to_string().to_string(), w.clone()), *v)).collect(),
            tag_counts: self.tag_counts.iter().map(|(k,v)| (k.to_string().to_string(), *v)).collect(),
            k_smooth: self.k_smooth,
        }
    }

    fn from_serde_model(m: HMMModelSerde) -> Self {
        let mut tag_from_str = |s: &str| POSTag::from_string(s);
        let tags: Vec<POSTag> = m.tags.iter().map(|s| tag_from_str(s)).collect();
        let vocabulary: HashSet<String> = m.vocabulary.into_iter().collect();
        let mut start_tag_counts = HashMap::new();
        for (k,v) in m.start_tag_counts { start_tag_counts.insert(POSTag::from_string(&k), v); }
        let mut transition_counts = HashMap::new();
        for ((a,b),v) in m.transition_counts { transition_counts.insert((POSTag::from_string(&a), POSTag::from_string(&b)), v); }
        let mut emission_counts = HashMap::new();
        for ((t,w),v) in m.emission_counts { emission_counts.insert((POSTag::from_string(&t), w), v); }
        let mut tag_counts = HashMap::new();
        for (k,v) in m.tag_counts { tag_counts.insert(POSTag::from_string(&k), v); }
        Self {
            tags,
            vocabulary,
            start_tag_counts,
            transition_counts,
            emission_counts,
            tag_counts,
            k_smooth: m.k_smooth,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pos_tag_creation() {
        let tagger = POSTagger::new();
        assert_eq!(tagger.tag_word("running"), POSTag::Gerund);
        assert_eq!(tagger.tag_word("quickly"), POSTag::Adverb);
        assert_eq!(tagger.tag_word("123"), POSTag::Number);
    }

    #[test]
    fn test_rule_based_tagger() {
        let tagger = RuleBasedPOSTagger::new();
        assert_eq!(tagger.tag_word("running"), POSTag::Gerund);
        assert_eq!(tagger.tag_word("quickly"), POSTag::Adverb);
        assert_eq!(tagger.tag_word("123"), POSTag::Number);
    }

    #[test]
    fn test_tag_to_string() {
        assert_eq!(POSTag::Noun.to_string(), "NN");
        assert_eq!(POSTag::Verb.to_string(), "VB");
        assert_eq!(POSTag::Adjective.to_string(), "JJ");
    }

    #[test]
    fn test_tag_from_string() {
        assert_eq!(POSTag::from_string("NN"), POSTag::Noun);
        assert_eq!(POSTag::from_string("VB"), POSTag::Verb);
        assert_eq!(POSTag::from_string("JJ"), POSTag::Adjective);
    }

    #[test]
    fn test_tagged_word() {
        let tagged = TaggedWord::new("hello".to_string(), POSTag::Interjection);
        assert_eq!(tagged.word, "hello");
        assert_eq!(tagged.tag, POSTag::Interjection);
        assert_eq!(tagged.confidence, 1.0);
    }
}

#[cfg(test)]
mod hmm_tests {
    use super::*;

    #[test]
    fn test_hmm_pos_tagger_basic() {
        // tiny training data
        let train = vec![
            vec![
                TaggedWord::new("The".to_string(), POSTag::Determiner),
                TaggedWord::new("dog".to_string(), POSTag::Noun),
                TaggedWord::new("barks".to_string(), POSTag::Verb),
            ],
            vec![
                TaggedWord::new("A".to_string(), POSTag::Determiner),
                TaggedWord::new("cat".to_string(), POSTag::Noun),
                TaggedWord::new("meows".to_string(), POSTag::Verb),
            ],
        ];
        let mut hmm = HMMPOSTagger::new().with_k_smoothing(0.5);
        hmm.train(&train);
        let sent = vec!["The".to_string(), "cat".to_string(), "barks".to_string()];
        let tagged = hmm.tag_sentence(&sent);
        assert_eq!(tagged.len(), 3);
        // likely DET NOUN VERB
        assert_eq!(tagged[0].tag, POSTag::Determiner);
        assert_eq!(tagged[1].tag, POSTag::Noun);
        assert_eq!(tagged[2].tag, POSTag::Verb);
    }
}

#[cfg(test)]
mod hmm_serde_tests {
    use super::*;

    #[test]
    fn test_hmm_serde_roundtrip_json() {
        let train = vec![
            vec![
                TaggedWord::new("The".to_string(), POSTag::Determiner),
                TaggedWord::new("cat".to_string(), POSTag::Noun),
                TaggedWord::new("meows".to_string(), POSTag::Verb),
            ],
        ];
        let mut hmm = HMMPOSTagger::new();
        hmm.train(&train);
        let json = hmm.to_json().unwrap();
        let hmm2 = HMMPOSTagger::from_json(&json).unwrap();
        let sent = vec!["The".to_string(), "cat".to_string(), "meows".to_string()];
        let tagged = hmm2.tag_sentence(&sent);
        assert_eq!(tagged[0].tag, POSTag::Determiner);
        assert_eq!(tagged[1].tag, POSTag::Noun);
        assert_eq!(tagged[2].tag, POSTag::Verb);
    }

    #[test]
    fn test_hmm_serde_roundtrip_cbor() {
        let train = vec![
            vec![
                TaggedWord::new("A".to_string(), POSTag::Determiner),
                TaggedWord::new("dog".to_string(), POSTag::Noun),
                TaggedWord::new("barks".to_string(), POSTag::Verb),
            ],
        ];
        let mut hmm = HMMPOSTagger::new();
        hmm.train(&train);
        let cbor = hmm.to_cbor().unwrap();
        let hmm2 = HMMPOSTagger::from_cbor(&cbor).unwrap();
        let sent = vec!["A".to_string(), "dog".to_string(), "barks".to_string()];
        let tagged = hmm2.tag_sentence(&sent);
        assert_eq!(tagged[0].tag, POSTag::Determiner);
        assert_eq!(tagged[1].tag, POSTag::Noun);
        assert_eq!(tagged[2].tag, POSTag::Verb);
    }
}
