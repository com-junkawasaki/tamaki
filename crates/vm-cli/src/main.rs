//! # Digital Computing System VM CLI
//!
//! Command-line interface for the Digital Computing System VM.
//! Provides tools for running simulations, benchmarks, and analysis.

use clap::{Parser, Subcommand};
use vm_core::Vm;
use vm_types::{Dag, Task, TaskId, Instruction, TaskCharacteristics, ComputationType};
use vm_memory::{MemorySystem, MemorySystemImpl};
use vm_cpu::{VonNeumannCore, VonNeumannCoreImpl};
use vm_scheduler::{DataflowRuntime, DataflowRuntimeImpl};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::fs;
use std::time::{Duration, Instant};
use anyhow::{Result, Context};

/// DAG file format for task graph definitions
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DagFile {
    pub tasks: Vec<TaskFile>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskFile {
    pub id: TaskId,
    pub name: Option<String>,
    #[serde(default)]
    pub operation: Vec<String>,
    #[serde(default)]
    pub dependencies: Vec<TaskId>,
    pub estimated_execution_time: u64,
    pub characteristics: TaskCharacteristicsFile,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskCharacteristicsFile {
    pub computation_type: String,
    pub data_size: usize,
    pub parallelism_factor: u32,
    pub memory_intensity: f32,
}

/// Digital Computing System VM - Command Line Interface
#[derive(Parser)]
#[command(name = "vm-cli")]
#[command(about = "Digital Computing System VM CLI")]
#[command(version = "0.1.0")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Run the VM with optional DAG file
    Run {
        /// Enable verbose output
        #[arg(short, long)]
        verbose: bool,
        /// Path to DAG file (JSON format)
        #[arg(short, long)]
        dag_file: Option<PathBuf>,
        /// Output format (table, json, csv)
        #[arg(short, long, default_value = "table")]
        output: String,
    },
    /// Run performance benchmarks
    Bench {
        /// Benchmark type (memory, cpu, scheduler, hardware)
        #[arg(short, long, default_value = "all")]
        bench_type: String,
    },
    /// Analyze VM performance
    Analyze {
        /// Analysis type (throughput, latency, utilization)
        #[arg(short, long, default_value = "throughput")]
        analysis_type: String,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Run { verbose, dag_file, output } => {
            let mut vm = Vm::new();

            if let Some(dag_path) = dag_file {
                if verbose {
                    println!("📄 Loading DAG from file: {}", dag_path.display());
                }
                let custom_dag = load_dag_from_file(&dag_path)?;
                vm.run_with_dag(custom_dag, verbose)
                    .map_err(|e| anyhow::anyhow!("VM execution failed: {}", e))?;
            } else {
                vm.run();
            }

            if verbose {
                println!("✅ Execution completed successfully");
            }
        }
        Commands::Bench { bench_type } => {
            println!("🏃 Running benchmarks: {}", bench_type);

            match bench_type.as_str() {
                "memory" => run_memory_benchmarks().await,
                "cpu" => run_cpu_benchmarks().await,
                "scheduler" => run_scheduler_benchmarks().await,
                "hardware" => run_hardware_benchmarks().await,
                "all" => {
                    run_memory_benchmarks().await;
                    run_cpu_benchmarks().await;
                    run_scheduler_benchmarks().await;
                    run_hardware_benchmarks().await;
                }
                _ => {
                    eprintln!("❌ Unknown benchmark type: {}", bench_type);
                    std::process::exit(1);
                }
            }
        }
        Commands::Analyze { analysis_type } => {
            println!("📊 Running analysis: {}", analysis_type);
            run_analysis(analysis_type);
        }
    }
}

/// Load DAG from JSON file
fn load_dag_from_file(path: &PathBuf) -> Result<Dag> {
    let content = fs::read_to_string(path)
        .with_context(|| format!("Failed to read DAG file: {}", path.display()))?;

    let dag_file: DagFile = serde_json::from_str(&content)
        .with_context(|| format!("Failed to parse DAG file as JSON: {}", path.display()))?;

    let tasks = dag_file.tasks.into_iter()
        .map(|task_file| {
            // Convert string instructions to Instructions enum
            let operation = task_file.operation.into_iter()
                .map(|instr| match instr.as_str() {
                    "Load" => Instruction::Load { dest_reg: 0, addr: 0 }, // Simplified
                    "Store" => Instruction::Store { src_reg: 0, addr: 0 }, // Simplified
                    "Add" => Instruction::Add { dest_reg: 0, src_reg1: 0, src_reg2: 1 }, // Simplified
                    "Sub" => Instruction::Sub { dest_reg: 0, src_reg1: 0, src_reg2: 1 }, // Simplified
                    "Jz" => Instruction::Jz { reg: 0, addr: 0 }, // Simplified
                    "Halt" => Instruction::Halt,
                    _ => Instruction::Halt, // Default to Halt for unknown instructions
                })
                .collect();

            // Convert computation type string to enum
            let computation_type = match task_file.characteristics.computation_type.as_str() {
                "GeneralPurpose" => ComputationType::GeneralPurpose,
                "HighlyParallel" => ComputationType::HighlyParallel,
                "Reconfigurable" => ComputationType::Reconfigurable,
                "MemoryBound" => ComputationType::MemoryBound,
                _ => ComputationType::GeneralPurpose, // Default
            };

            Task {
                id: task_file.id,
                operation,
                dependencies: task_file.dependencies,
                estimated_execution_time: task_file.estimated_execution_time,
                characteristics: TaskCharacteristics {
                    computation_type,
                    data_size: task_file.characteristics.data_size,
                    parallelism_factor: task_file.characteristics.parallelism_factor,
                    memory_intensity: task_file.characteristics.memory_intensity,
                },
            }
        })
        .collect();

    Ok(Dag { tasks })
}

async fn run_memory_benchmarks() {
    println!("🧠 Memory System Benchmarks");
    println!("  Running performance tests...");

    // Create memory system
    let mut memory = MemorySystemImpl::new(1024 * 1024); // 1MB

    // Benchmark sequential writes
    let start = Instant::now();
    for i in 0..10000 {
        memory.write(i % 1024, (i % 256) as u8);
    }
    let sequential_write_time = start.elapsed();

    // Benchmark sequential reads
    let start = Instant::now();
    let mut sum = 0u64;
    for i in 0..10000 {
        sum += memory.read(i % 1024) as u64;
    }
    let sequential_read_time = start.elapsed();

    // Benchmark random access
    let start = Instant::now();
    let mut rng = 12345u64;
    for _ in 0..10000 {
        rng = rng.wrapping_mul(1103515245).wrapping_add(12345);
        let addr = (rng % 1024) as u64;
        memory.write(addr, (rng % 256) as u8);
    }
    let random_access_time = start.elapsed();

    println!("  📊 Results:");
    println!("    Sequential writes (10K ops): {:.2} μs/op", sequential_write_time.as_micros() as f64 / 10000.0);
    println!("    Sequential reads (10K ops):  {:.2} μs/op", sequential_read_time.as_micros() as f64 / 10000.0);
    println!("    Random access (10K ops):     {:.2} μs/op", random_access_time.as_micros() as f64 / 10000.0);
}

async fn run_cpu_benchmarks() {
    println!("⚡ CPU Core Benchmarks");
    println!("  Running performance tests...");

    // Create CPU core and memory
    let mut cpu = VonNeumannCoreImpl::new();
    let mut memory = MemorySystemImpl::new(1024);

    // Test simple program execution
    let start = Instant::now();
    for _ in 0..1000 {
        cpu = VonNeumannCoreImpl::new(); // Reset CPU
        cpu.run(&mut memory);
    }
    let program_execution_time = start.elapsed();

    println!("  📊 Results:");
    println!("    Program execution (1K runs): {:.2} μs/run", program_execution_time.as_micros() as f64 / 1000.0);
}

async fn run_scheduler_benchmarks() {
    println!("🎯 Scheduler Benchmarks");
    println!("  Running performance tests...");

    let scheduler = DataflowRuntimeImpl::new();

    // Create test DAGs of different sizes
    let small_dag = create_benchmark_dag(10);
    let medium_dag = create_benchmark_dag(50);
    let large_dag = create_benchmark_dag(100);

    // Benchmark topological sorting
    let start = Instant::now();
    for _ in 0..100 {
        let _ = scheduler.schedule_dag(&small_dag);
    }
    let small_sort_time = start.elapsed();

    let start = Instant::now();
    for _ in 0..10 {
        let _ = scheduler.schedule_dag(&medium_dag);
    }
    let medium_sort_time = start.elapsed();

    let start = Instant::now();
    for _ in 0..5 {
        let _ = scheduler.schedule_dag(&large_dag);
    }
    let large_sort_time = start.elapsed();

    // Benchmark critical path analysis
    let start = Instant::now();
    for _ in 0..100 {
        let _ = scheduler.schedule_with_critical_path(&small_dag);
    }
    let small_critical_time = start.elapsed();

    println!("  📊 Results:");
    println!("    DAG sorting (10 tasks):  {:.2} μs/op", small_sort_time.as_micros() as f64 / 100.0);
    println!("    DAG sorting (50 tasks):  {:.2} μs/op", medium_sort_time.as_micros() as f64 / 10.0);
    println!("    DAG sorting (100 tasks): {:.2} μs/op", large_sort_time.as_micros() as f64 / 5.0);
    println!("    Critical path (10 tasks): {:.2} μs/op", small_critical_time.as_micros() as f64 / 100.0);
}

/// Create a benchmark DAG with specified number of tasks
fn create_benchmark_dag(size: usize) -> Dag {
    let mut tasks = Vec::new();

    for i in 0..size {
        let deps = if i > 0 {
            vec![(i - 1) as TaskId]
        } else {
            vec![]
        };

        let task = Task {
            id: i as TaskId,
            operation: vec![Instruction::Halt],
            dependencies: deps,
            estimated_execution_time: (i as u64 * 10) + 50,
            characteristics: TaskCharacteristics {
                computation_type: ComputationType::GeneralPurpose,
                data_size: 1024,
                parallelism_factor: 1,
                memory_intensity: 0.5,
            },
        };
        tasks.push(task);
    }

    Dag { tasks }
}

fn run_hardware_benchmarks() {
    println!("🔧 Hardware Dispatch Benchmarks");
    println!("  - Tile selection algorithms");
    println!("  - Task-hardware matching");
    println!("  - Load balancing");
    // TODO: Implement actual benchmarks
}

fn run_analysis(analysis_type: String) {
    match analysis_type.as_str() {
        "throughput" => {
            println!("📈 Throughput Analysis");
            println!("  - Tasks per second");
            println!("  - Memory bandwidth utilization");
            println!("  - Hardware tile utilization");
        }
        "latency" => {
            println!("⏱️  Latency Analysis");
            println!("  - Task scheduling latency");
            println!("  - Memory access latency");
            println!("  - Inter-tile communication latency");
        }
        "utilization" => {
            println!("📊 Utilization Analysis");
            println!("  - CPU core utilization");
            println!("  - Memory system utilization");
            println!("  - Hardware tile utilization");
        }
        _ => {
            eprintln!("❌ Unknown analysis type: {}", analysis_type);
            std::process::exit(1);
        }
    }
}
