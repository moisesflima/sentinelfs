//! Reproducible benchmarks for the hashing layer.
//!
//! Run with: `cargo bench`

use criterion::{black_box, criterion_group, criterion_main, Criterion};
use sentinelfs::scanner::hashing::{hash_bytes, hash_file, HashAlgorithm};
use std::fs::File;
use std::io::Write;

fn bench_hash_small(c: &mut Criterion) {
    let data = b"a small buffer to hash";
    c.bench_function("hash_bytes_small", |b| {
        b.iter(|| hash_bytes(black_box(data), HashAlgorithm::Sha256))
    });
}

fn bench_hash_medium(c: &mut Criterion) {
    let data = vec![0x5Au8; 1024 * 1024]; // 1 MiB
    c.bench_function("hash_bytes_1mib", |b| {
        b.iter(|| hash_bytes(black_box(&data), HashAlgorithm::Sha256))
    });
}

fn bench_hash_file(c: &mut Criterion) {
    let tmp = std::env::temp_dir().join(format!("sentinelfs-bench-{}.bin", std::process::id()));
    {
        let mut f = File::create(&tmp).unwrap();
        f.write_all(&vec![0x42u8; 4 * 1024 * 1024]).unwrap(); // 4 MiB
    }
    c.bench_function("hash_file_4mib", |b| {
        b.iter(|| hash_file(black_box(&tmp), HashAlgorithm::Sha256).unwrap())
    });
    std::fs::remove_file(&tmp).ok();
}

criterion_group!(benches, bench_hash_small, bench_hash_medium, bench_hash_file);
criterion_main!(benches);
