use criterion::{criterion_group, criterion_main, Criterion, black_box};
use nlktrs::{Tokenizer, Stemmer};

fn bench_stem(c: &mut Criterion) {
    let tokenizer = Tokenizer::new();
    let stemmer = Stemmer::new("english").unwrap();
    let text = "Running runners jumped quickly over jumping dogs in different running scenarios.";
    let tokens = tokenizer.tokenize(text);

    c.bench_function("stem_english", |b| {
        b.iter(|| {
            let out: Vec<String> = tokens.iter().map(|t| stemmer.stem(black_box(t))).collect();
            black_box(out);
        })
    });
}

criterion_group!(benches, bench_stem);
criterion_main!(benches);
