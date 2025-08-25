use clap::{Parser, Subcommand, Args, ValueEnum};
use nlktrs::*;

#[derive(Parser)]
#[command(name = "nlktrs", version, about = "NLKTRS CLI - Natural Language Toolkit for Rust")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Tokenize text
    Tokenize { text: String, #[arg(long)] sentence: bool },
    /// Stem words in text (English)
    Stem { text: String },
    /// POS tag words in text (rule-based)
    Pos { text: String },
    /// Text statistics
    Stats { text: String },
    /// Sentiment analysis (lexicon-based)
    Sentiment { text: String },
    /// Named Entity Recognition (rule-based baseline)
    Ner { text: String },
    /// Load a corpus and print stats
    CorpusStats(CorpusStatsArgs),
}

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, ValueEnum)]
enum CorpusFmt { Plaintext, Jsonl, Csv }

#[derive(Args)]
struct CorpusStatsArgs {
    /// Path to file or directory
    #[arg(long)]
    path: String,
    /// Format of the corpus: plaintext | jsonl | csv
    #[arg(long, value_enum)]
    format: CorpusFmt,
    /// CSV content column name (required for csv format)
    #[arg(long)]
    content_field: Option<String>,
    /// Optional corpus name for reporting
    #[arg(long)]
    name: Option<String>,
    /// Optional description
    #[arg(long)]
    description: Option<String>,
}

fn main() -> anyhow::Result<()> {
    env_logger::init();
    let cli = Cli::parse();

    match cli.command {
        Commands::Tokenize { text, sentence } => {
            let tokenizer = if sentence {
                Tokenizer::with_config(tokenize::TokenizerConfig { strategy: tokenize::TokenizationStrategy::Sentence, ..Default::default() })
            } else {
                Tokenizer::new()
            };
            let tokens = tokenizer.tokenize(&text);
            println!("{}", serde_json::to_string_pretty(&tokens)?);
        }
        Commands::Stem { text } => {
            let stemmer = Stemmer::new("english")?;
            let tokenizer = Tokenizer::new();
            let tokens = tokenizer.tokenize(&text);
            let stemmed: Vec<String> = tokens.iter().map(|t| stemmer.stem(t)).collect();
            println!("{}", serde_json::to_string_pretty(&stemmed)?);
        }
        Commands::Pos { text } => {
            let tokenizer = Tokenizer::new();
            let tokens = tokenizer.tokenize(&text);
            let tagger = POSTagger::new();
            let tagged = tagger.tag_sentence(&tokens);
            let json: Vec<_> = tagged.into_iter().map(|tw| (tw.word, tw.tag.to_string())).collect();
            println!("{}", serde_json::to_string_pretty(&json)?);
        }
        Commands::Stats { text } => {
            let chars = utils::TextStats::char_count(&text);
            let words = utils::TextStats::word_count(&text);
            let sentences = utils::TextStats::sentence_count(&text);
            let avg = utils::TextStats::avg_word_length(&text);
            #[derive(serde::Serialize)]
            struct Stats { chars: usize, words: usize, sentences: usize, avg_word_length: f64 }
            println!("{}", serde_json::to_string_pretty(&Stats { chars, words, sentences, avg_word_length: avg })?);
        }
        Commands::Sentiment { text } => {
            let sa = SentimentAnalyzer::new();
            let res = sa.analyze(&text);
            #[derive(serde::Serialize)]
            struct Output { score: f64, label: String }
            let out = Output { score: res.score, label: match res.label { SentimentLabel::Positive => "positive".into(), SentimentLabel::Negative => "negative".into(), SentimentLabel::Neutral => "neutral".into() } };
            println!("{}", serde_json::to_string_pretty(&out)?);
        }
        Commands::Ner { text } => {
            let ner = NERTagger::new();
            let spans = ner.tag(&text);
            #[derive(serde::Serialize)]
            struct Span { entity_type: String, text: String, start: usize, end: usize }
            let out: Vec<Span> = spans.into_iter().map(|s| Span { entity_type: match s.entity_type { EntityType::Person => "PERSON".into(), EntityType::Organization => "ORG".into(), EntityType::Location => "LOC".into(), EntityType::Date => "DATE".into() }, text: s.text, start: s.start, end: s.end }).collect();
            println!("{}", serde_json::to_string_pretty(&out)?);
        }
        Commands::CorpusStats(args) => {
            use nlktrs::corpus::{CorpusRegistry, CorpusMeta, CorpusFormat};
            let mut reg = CorpusRegistry::new();
            let name = args.name.clone().unwrap_or_else(|| "corpus".to_string());
            let description = args.description.clone().unwrap_or_else(|| "CLI corpus".to_string());
            let path = std::path::PathBuf::from(&args.path);
            let format = match args.format {
                CorpusFmt::Plaintext => CorpusFormat::PlainText,
                CorpusFmt::Jsonl => CorpusFormat::JsonLines,
                CorpusFmt::Csv => {
                    let f = args.content_field.clone().unwrap_or_else(|| "content".into());
                    CorpusFormat::Csv { content_field: f }
                }
            };
            reg.register(CorpusMeta { 
                name: name.clone(), 
                description, 
                license: None, 
                source_url: None, 
                format, 
                path,
                language: None,
                domain: None,
                size_estimate: None,
                validation_rules: None,
            });
            let corpus = reg.load(&name)?;
            let stats = corpus.get_stats();
            #[derive(serde::Serialize)]
            struct Out<'a> {
                name: String,
                document_count: usize,
                total_words: usize,
                total_chars: usize,
                unique_words: usize,
                avg_words_per_doc: f64,
                avg_chars_per_doc: f64,
                top_words: Vec<(&'a String, &'a usize)>,
            }
            let mut top = stats.get_most_common_words(20);
            println!("{}", serde_json::to_string_pretty(&Out {
                name,
                document_count: stats.document_count,
                total_words: stats.total_words,
                total_chars: stats.total_chars,
                unique_words: stats.unique_words,
                avg_words_per_doc: stats.avg_words_per_doc,
                avg_chars_per_doc: stats.avg_chars_per_doc,
                top_words: top.drain(..).collect(),
            })?);
        }
    }

    Ok(())
}
