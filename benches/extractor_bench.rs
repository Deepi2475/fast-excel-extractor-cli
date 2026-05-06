use criterion::{criterion_group, criterion_main, Criterion};

fn normalize_rows_benchmark(c: &mut Criterion) {
    let rows: Vec<Vec<String>> = (0..10_000)
        .map(|row| {
            (0..25)
                .map(|col| format!("r{row}_c{col}"))
                .collect::<Vec<_>>()
        })
        .collect();

    c.bench_function("clone normalized string rows", |b| {
        b.iter(|| {
            let copy = rows.clone();
            criterion::black_box(copy);
        });
    });
}

criterion_group!(benches, normalize_rows_benchmark);
criterion_main!(benches);
