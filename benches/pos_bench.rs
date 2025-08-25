use criterion::{criterion_group, criterion_main, Criterion, black_box};
use nlktrs::{Tokenizer, POSTagger};

fn bench_pos(c: &mut Criterion) {
    let tokenizer = Tokenizer::new();
    let tagger = POSTagger::new();
    let text = "The quick brown fox jumps over the lazy dog. This is a sample sentence to test POS tagging.";
    let tokens = tokenizer.tokenize(text);

    c.bench_function("pos_rule_based", |b| {
        b.iter(|| {
            let tagged = tagger.tag_sentence(black_box(&tokens));
            black_box(tagged);
        })
    });
}

criterion_group!(benches, bench_pos);
criterion_main!(benches);
