use criterion::{Criterion, criterion_group, criterion_main};
use lru_cache::{Cache, CacheStore};

fn bench_get(c: &mut Criterion) {
    let cache = Cache::new(1000);
    for i in 0..1000 {
        cache.put(i, i);
    }

    c.bench_function("lru get", |b| {
        b.iter(|| {
            cache.get(&500);
        })
    });
}

fn bench_put(c: &mut Criterion) {
    c.bench_function("lru put", |b| {
        let cache = Cache::new(1000);
        b.iter(|| {
            cache.put(1, 1);
        })
    });
}

criterion_group!(benches, bench_get, bench_put);
criterion_main!(benches);
