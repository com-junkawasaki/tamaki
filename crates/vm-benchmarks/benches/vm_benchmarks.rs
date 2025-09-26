use criterion::{black_box, criterion_group, criterion_main, Criterion};
use vm_types::{VmTime, Energy, PhiScore, DnaFragment, BASE_LIFESPAN_IN_NANOS};
use vm_actor::BaseActor;
use vm_source_chain::SourceChain;
use vm_meta_dna::{MetaDna, Action};
use std::time::SystemTime;

fn bench_actor_creation(c: &mut Criterion) {
    let mut group = c.benchmark_group("actor_creation");

    group.bench_function("create_base_actor", |b| {
        b.iter(|| {
            let dna = vec![
                DnaFragment("test_dna_1".to_string()),
                DnaFragment("test_dna_2".to_string()),
            ];
            let birth_time = VmTime(SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos());

            let actor = BaseActor::new(dna, birth_time);
            black_box(actor);
        });
    });

    group.finish();
}

fn bench_source_chain_operations(c: &mut Criterion) {
    let mut group = c.benchmark_group("source_chain_operations");

    group.bench_function("create_source_chain", |b| {
        b.iter(|| {
            let actor_id = vm_types::ActorId("test_actor".to_string());
            let genesis_payload = vm_types::EntryPayload::StateChangeEvent(vm_types::StateChange {
                description: "genesis".to_string(),
                state_diff: serde_json::json!({"energy": 1000}),
            });

            let chain = SourceChain::new(actor_id, genesis_payload);
            black_box(chain);
        });
    });

    group.bench_function("append_entry", |b| {
        b.iter(|| {
            let actor_id = vm_types::ActorId("test_actor".to_string());
            let genesis_payload = vm_types::EntryPayload::StateChangeEvent(vm_types::StateChange {
                description: "genesis".to_string(),
                state_diff: serde_json::json!({"energy": 1000}),
            });

            let mut chain = SourceChain::new(actor_id, genesis_payload);

            for i in 0..100 {
                let payload = vm_types::EntryPayload::StateChangeEvent(vm_types::StateChange {
                    description: format!("change_{}", i),
                    state_diff: serde_json::json!({"value": i}),
                });
                chain.append_entry(payload, VmTime(i as u128));
            }

            black_box(chain);
        });
    });

    group.finish();
}

fn bench_meta_dna_operations(c: &mut Criterion) {
    let mut group = c.benchmark_group("meta_dna_operations");

    group.bench_function("create_meta_dna", |b| {
        b.iter(|| {
            let meta_dna = MetaDna::standard();
            black_box(meta_dna);
        });
    });

    group.bench_function("apply_energetic_gradient", |b| {
        b.iter(|| {
            let meta_dna = MetaDna::standard();
            let actor_id = vm_types::ActorId("test_actor".to_string());
            let action = Action::EvolveDna;
            let current_phi = PhiScore(0.7);
            let current_energy = Energy(1000);

            let adjustment = meta_dna.validate_and_get_energy_adjustment(
                &actor_id,
                &action,
                current_phi,
                current_energy,
            );

            black_box(adjustment);
        });
    });

    group.finish();
}

fn bench_encryption_operations(c: &mut Criterion) {
    let mut group = c.benchmark_group("encryption_operations");

    group.bench_function("generate_encryption_key", |b| {
        b.iter(|| {
            let key = vm_types::ActorEncryptionKey::generate();
            black_box(key);
        });
    });

    group.bench_function("encrypt_decrypt_1kb", |b| {
        b.iter(|| {
            let key = vm_types::ActorEncryptionKey::generate();
            let data = vec![0u8; 1024]; // 1KB of data

            let encrypted = key.encrypt(&data).unwrap();
            let decrypted = key.decrypt(&encrypted).unwrap();

            black_box((encrypted, decrypted));
        });
    });

    group.finish();
}

fn bench_time_operations(c: &mut Criterion) {
    let mut group = c.benchmark_group("time_operations");

    group.bench_function("get_current_vm_time", |b| {
        b.iter(|| {
            let current_time = VmTime(SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos());
            black_box(current_time);
        });
    });

    group.bench_function("calculate_age", |b| {
        b.iter(|| {
            let birth_time = VmTime(0);
            let current_time = VmTime(1_000_000_000_000); // 1 second in nanoseconds

            let age = current_time.0.saturating_sub(birth_time.0);
            black_box(age);
        });
    });

    group.finish();
}

criterion_group!(
    benches,
    bench_actor_creation,
    bench_source_chain_operations,
    bench_meta_dna_operations,
    bench_encryption_operations,
    bench_time_operations
);
criterion_main!(benches);