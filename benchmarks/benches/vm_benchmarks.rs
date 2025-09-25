use criterion::{black_box, criterion_group, criterion_main, Criterion};
use vm_types::{Dag, Task, TaskCharacteristics, ComputationType, Instruction, TaskId};
use dataflow_runtime::{DataflowRuntime, DataflowRuntimeImpl};
use memory_system::{MemorySystem, MemorySystemImpl};
use von_neumann_core::{VonNeumannCore, VonNeumannCoreImpl};

fn create_large_dag(size: usize) -> Dag {
    let mut tasks = Vec::new();

    // Create tasks with dependencies forming a diamond pattern
    for i in 0..size {
        let deps: Vec<TaskId> = if i < size / 2 {
            vec![]
        } else if i < size * 3 / 4 {
            vec![(i - size / 2) as TaskId]
        } else {
            vec![(i - size / 4) as TaskId, (i - size / 4 + 1) as TaskId]
        };

        let comp_type = match i % 4 {
            0 => ComputationType::GeneralPurpose,
            1 => ComputationType::HighlyParallel,
            2 => ComputationType::MemoryBound,
            _ => ComputationType::Reconfigurable,
        };

        let task = Task {
            id: i as u64,
            operation: vec![Instruction::Halt],
            dependencies: deps,
            estimated_execution_time: (i % 10 + 1) as u64,
            characteristics: TaskCharacteristics {
                computation_type: comp_type,
                data_size: (i * 1024) as usize,
                parallelism_factor: ((i % 8) + 1) as u32,
                memory_intensity: (i % 100) as f32 / 100.0,
            },
        };
        tasks.push(task);
    }

    Dag { tasks }
}

fn bench_dag_scheduling(c: &mut Criterion) {
    let mut group = c.benchmark_group("dag_scheduling");

    for size in [10, 50, 100].iter() {
        let dag = create_large_dag(*size);
        let runtime = DataflowRuntimeImpl::new();

        group.bench_with_input(format!("size_{}", size), &dag, |b, dag| {
            b.iter(|| {
                let _result = runtime.schedule_dag(black_box(dag));
            });
        });
    }
    group.finish();
}

fn bench_critical_path_calculation(c: &mut Criterion) {
    let mut group = c.benchmark_group("critical_path");

    for size in [10, 50, 100].iter() {
        let dag = create_large_dag(*size);
        let runtime = DataflowRuntimeImpl::new();

        group.bench_with_input(format!("size_{}", size), &dag, |b, dag| {
            b.iter(|| {
                let _result = runtime.schedule_with_critical_path(black_box(dag));
            });
        });
    }
    group.finish();
}

fn bench_memoization(c: &mut Criterion) {
    let mut group = c.benchmark_group("memoization");

    let dag = create_large_dag(100);
    let mut runtime = DataflowRuntimeImpl::new();

    // Pre-populate cache with some results
    for task in &dag.tasks[0..10] {
        runtime.cache_task_result(task, vec![42; 8]);
    }

    group.bench_function("schedule_with_memoization", |b| {
        b.iter(|| {
            let _result = runtime.schedule_dag(black_box(&dag));
        });
    });

    group.finish();
}

fn bench_memory_operations(c: &mut Criterion) {
    let mut group = c.benchmark_group("memory_operations");

    let mut memory = MemorySystemImpl::new(1024 * 1024); // 1MB

    group.bench_function("sequential_writes", |b| {
        b.iter(|| {
            for addr in 0..1000 {
                memory.write(addr, (addr % 256) as u8);
            }
        });
    });

    group.bench_function("sequential_reads", |b| {
        b.iter(|| {
            for addr in 0..1000 {
                black_box(memory.read(addr));
            }
        });
    });

    group.bench_function("random_access", |b| {
        b.iter(|| {
            for _ in 0..1000 {
                let addr = (rand::random::<u64>() % 1000000) as u64;
                memory.write(addr, (addr % 256) as u8);
                black_box(memory.read(addr));
            }
        });
    });

    group.finish();
}

fn bench_von_neumann_execution(c: &mut Criterion) {
    let mut group = c.benchmark_group("von_neumann_core");

    let mut core = VonNeumannCoreImpl::new();
    let mut memory = MemorySystemImpl::new(1024);

    group.bench_function("program_execution", |b| {
        b.iter(|| {
            core.run(black_box(&mut memory));
        });
    });

    group.finish();
}

fn bench_hardware_dispatch(c: &mut Criterion) {
    let mut group = c.benchmark_group("hardware_dispatch");

    let runtime = DataflowRuntimeImpl::new();
    let task = Task {
        id: 1,
        operation: vec![Instruction::Halt],
        dependencies: vec![],
        estimated_execution_time: 100,
        characteristics: TaskCharacteristics {
            computation_type: ComputationType::HighlyParallel,
            data_size: 1024 * 1024,
            parallelism_factor: 8,
            memory_intensity: 0.8,
        },
    };

    // Create available hardware tiles for dispatch testing
    let tiles = vec![
        vm_types::HardwareTile {
            id: 0,
            characteristics: vm_types::HardwareCharacteristics {
                tile_type: vm_types::HardwareTileType::CPU,
                compute_units: 8,
                memory_bandwidth: 50_000_000_000,
                power_efficiency: 0.8,
                current_load: 0.2,
            },
            is_available: true,
        },
        vm_types::HardwareTile {
            id: 1,
            characteristics: vm_types::HardwareCharacteristics {
                tile_type: vm_types::HardwareTileType::GPU,
                compute_units: 1024,
                memory_bandwidth: 1_000_000_000_000,
                power_efficiency: 0.6,
                current_load: 0.3,
            },
            is_available: true,
        },
    ];

    group.bench_function("task_hardware_dispatch", |b| {
        b.iter(|| {
            let _tile = runtime.dispatch_to_hardware(
                black_box(&task),
                black_box(&tiles)
            );
        });
    });

    group.finish();
}

criterion_group!(
    benches,
    bench_dag_scheduling,
    bench_critical_path_calculation,
    bench_memoization,
    bench_memory_operations,
    bench_von_neumann_execution,
    bench_hardware_dispatch
);
criterion_main!(benches);
