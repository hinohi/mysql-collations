use std::hint::black_box;

use criterion::{Criterion, criterion_group, criterion_main};
use mysql_collations::{
    Collation, Utf8mb4_0900AiCi, Utf8mb4Bin, Utf8mb4GeneralCi, Utf8mb4UnicodeCi,
};

/// Pairs that differ only in their last character, so `compare` reads both
/// strings to the end.
const INPUTS: &[(&str, &str, &str)] = &[
    (
        "ascii",
        "The quick brown fox jumps over the lazy dog",
        "The quick brown fox jumps over the lazy cat",
    ),
    (
        "latin",
        "Ärger über Öl und Straße in Göteborg",
        "Ärger über Öl und Straße in Göteborh",
    ),
    (
        "japanese",
        "東京都千代田区丸の内一丁目アパート",
        "東京都千代田区丸の内一丁目アパーチ",
    ),
];

fn bench<C: Collation>(c: &mut Criterion) {
    let mut group = c.benchmark_group(C::NAME);
    for &(label, left, right) in INPUTS {
        group.bench_function(format!("compare/{label}"), |b| {
            b.iter(|| C::compare(black_box(left), black_box(right)))
        });
        group.bench_function(format!("sort_key/{label}"), |b| {
            b.iter(|| C::sort_key(black_box(left)))
        });
    }
    group.finish();
}

fn baseline(c: &mut Criterion) {
    let mut group = c.benchmark_group("str");
    for &(label, left, right) in INPUTS {
        group.bench_function(format!("cmp/{label}"), |b| {
            b.iter(|| black_box(left).cmp(black_box(right)))
        });
    }
    group.finish();
}

criterion_group!(
    benches,
    baseline,
    bench::<Utf8mb4Bin>,
    bench::<Utf8mb4GeneralCi>,
    bench::<Utf8mb4UnicodeCi>,
    bench::<Utf8mb4_0900AiCi>,
);
criterion_main!(benches);
