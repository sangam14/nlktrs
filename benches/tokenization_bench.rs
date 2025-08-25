use criterion::{criterion_group, criterion_main, Criterion, black_box};
use nlktrs::Tokenizer;

fn bench_tokenize(c: &mut Criterion) {
    let tokenizer = Tokenizer::new();
    let text = "The quick brown fox jumps over the lazy dog. This is a sample text for demonstration. \
        Emojis 🙂🙃😉 and hashtags #rust #nlp and mentions @you are included!";

    c.bench_function("tokenize_word", |b| {
        b.iter(|| {
            let tokens = tokenizer.tokenize(black_box(text));
            black_box(tokens);
        })
    });
}

criterion_group!(benches, bench_tokenize);
criterion_main!(benches);
