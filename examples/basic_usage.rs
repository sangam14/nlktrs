use nlktrs::*;

fn main() -> NlktrsResult<()> {
    println!("=== NLKTRS - Natural Language Toolkit for Rust ===\n");
    
    // Example text
    let text = "The quick brown fox jumps over the lazy dog. This is a sample text for demonstration.";
    
    println!("Original text: {}", text);
    println!();
    
    // 1. Tokenization
    println!("1. TOKENIZATION");
    println!("===============");
    
    let tokenizer = Tokenizer::new();
    let tokens = tokenizer.tokenize(text);
    println!("Tokens: {:?}", tokens);
    
    let sentences = Tokenizer::with_config(tokenize::TokenizerConfig {
        strategy: tokenize::TokenizationStrategy::Sentence,
        ..Default::default()
    }).tokenize(text);
    println!("Sentences: {:?}", sentences);
    
    let bigrams = tokenizer.bigrams(&tokens);
    println!("Bigrams: {:?}", bigrams);
    println!();
    
    // 2. Stemming
    println!("2. STEMMING");
    println!("===========");
    
    let stemmer = Stemmer::new("english")?;
    let stemmed_words: Vec<String> = tokens.iter()
        .map(|token| stemmer.stem(token))
        .collect();
    println!("Stemmed words: {:?}", stemmed_words);
    println!();
    
    // 3. Part-of-Speech Tagging
    println!("3. PART-OF-SPEECH TAGGING");
    println!("=========================");
    
    let pos_tagger = POSTagger::new();
    let tagged_words = pos_tagger.tag_sentence(&tokens);
    
    for tagged in &tagged_words {
        println!("{} -> {}", tagged.word, tagged.tag.to_string());
    }
    println!();
    
    // 4. Text Statistics
    println!("4. TEXT STATISTICS");
    println!("==================");
    
    let char_count = utils::TextStats::char_count(text);
    let word_count = utils::TextStats::word_count(text);
    let sentence_count = utils::TextStats::sentence_count(text);
    let avg_word_length = utils::TextStats::avg_word_length(text);
    
    println!("Character count: {}", char_count);
    println!("Word count: {}", word_count);
    println!("Sentence count: {}", sentence_count);
    println!("Average word length: {:.2}", avg_word_length);
    println!();
    
    // 5. Text Cleaning
    println!("5. TEXT CLEANING");
    println!("================");
    
    let cleaned = utils::TextCleaner::clean(text);
    println!("Cleaned: {}", cleaned);
    
    let for_analysis = utils::TextCleaner::clean_for_analysis(text);
    println!("For analysis: {}", for_analysis);
    println!();
    
    // 6. Language Detection
    println!("6. LANGUAGE DETECTION");
    println!("=====================");
    
    if let Some(lang) = utils::LanguageDetector::detect(text) {
        println!("Detected language: {:?}", lang);
    } else {
        println!("Could not detect language");
    }
    println!();
    
    // 7. String Similarity
    println!("7. STRING SIMILARITY");
    println!("====================");
    
    let s1 = "hello world";
    let s2 = "hello world!";
    let s3 = "goodbye world";
    
    let lev_dist = utils::StringSimilarity::levenshtein_distance(s1, s2);
    let jaro_sim = utils::StringSimilarity::jaro_winkler_similarity(s1, s2);
    let cosine_sim = utils::StringSimilarity::cosine_similarity(s1, s3);
    
    println!("Levenshtein distance between '{}' and '{}': {}", s1, s2, lev_dist);
    println!("Jaro-Winkler similarity between '{}' and '{}': {:.3}", s1, s2, jaro_sim);
    println!("Cosine similarity between '{}' and '{}': {:.3}", s1, s3, cosine_sim);
    println!();
    
    // 8. Corpus Management
    println!("8. CORPUS MANAGEMENT");
    println!("====================");
    
    let mut corpus = Corpus::new("example".to_string());
    
    // Add some example documents
    corpus.add_document(corpus::Document::new(
        "doc1".to_string(),
        "The quick brown fox jumps over the lazy dog.".to_string()
    ));
    
    corpus.add_document(corpus::Document::new(
        "doc2".to_string(),
        "A quick brown dog jumps over the lazy fox.".to_string()
    ));
    
    corpus.update_stats();
    let stats = corpus.get_stats();
    
    println!("Corpus: {}", corpus.name);
    println!("Document count: {}", stats.document_count);
    println!("Total words: {}", stats.total_words);
    println!("Unique words: {}", stats.unique_words);
    println!("Average words per document: {:.2}", stats.avg_words_per_doc);
    println!();
    
    // 9. Stop Words
    println!("9. STOP WORDS");
    println!("=============");
    
    let stop_words = utils::get_stop_words("english");
    println!("English stop words count: {}", stop_words.len());
    println!("First 10 stop words: {:?}", &stop_words[..10.min(stop_words.len())]);
    println!();
    
    // 10. Built-in Resources (using utils instead of download)
    println!("10. BUILT-IN RESOURCES");
    println!("======================");
    
    let builtin_stop_words = utils::get_stop_words("english");
    let common_words = vec!["the", "be", "to", "of", "and", "a", "in", "that", "have", "i"];
    let punctuation = vec![".", ",", "!", "?", ";", ":", "-", "_"];
    
    println!("Built-in stop words: {}", builtin_stop_words.len());
    println!("Common English words: {}", common_words.len());
    println!("Punctuation marks: {}", punctuation.len());
    
    println!("\n=== Example completed successfully! ===");
    
    Ok(())
}
