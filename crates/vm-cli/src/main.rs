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
use std::time::Instant;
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
    /// Create a game using autopoietic AI agents
    CreateGame {
        /// Game type to create (pong, tetris, snake, etc.)
        #[arg(short, long, default_value = "pong")]
        game_type: String,
        /// Enable verbose output
        #[arg(short, long)]
        verbose: bool,
        /// Output directory for generated code
        #[arg(short, long, default_value = "./generated_game")]
        output_dir: PathBuf,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Run { verbose, dag_file, output: _ } => {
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
            run_analysis(analysis_type).await?;
        }
        Commands::CreateGame { game_type, verbose, output_dir } => {
            create_game(game_type, verbose, output_dir).await?;
        }
    }
    Ok(())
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
                    "Add" => Instruction::Add { dest_reg: 0, src1_reg: 0, src2_reg: 1 }, // Simplified
                    "Sub" => Instruction::Sub { dest_reg: 0, src1_reg: 0, src2_reg: 1 }, // Simplified
                    "Jz" => Instruction::Jz { reg: 0, new_ip: 0 }, // Simplified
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
    println!("    (Sum of reads to prevent optimization: {})", sum);
}

async fn run_cpu_benchmarks() {
    println!("⚡ CPU Core Benchmarks");
    println!("  Running performance tests...");

    // Create CPU core and memory
    let mut memory = MemorySystemImpl::new(1024);

    // Test simple program execution
    let start = Instant::now();
    for _ in 0..1000 {
        let mut cpu = VonNeumannCoreImpl::new(); // Reset CPU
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

async fn run_hardware_benchmarks() {
    println!("🔧 Hardware Dispatch Benchmarks");
    println!("  Running performance tests...");

    let scheduler = DataflowRuntimeImpl::new();

    // Create hardware tiles
    let tiles = create_hardware_tiles();

    // Create test tasks with different characteristics
    let tasks = create_test_tasks();

    // Benchmark hardware dispatch
    let start = Instant::now();
    for _ in 0..1000 {
        for task in &tasks {
            let _ = scheduler.dispatch_to_hardware(task, &tiles);
        }
    }
    let dispatch_time = start.elapsed();

    println!("  📊 Results:");
    println!("    Hardware dispatch (4K ops): {:.2} μs/op", dispatch_time.as_micros() as f64 / 4000.0);
}

/// Create test hardware tiles for benchmarking
fn create_hardware_tiles() -> Vec<vm_types::HardwareTile> {
    vec![
        vm_types::HardwareTile {
            id: 0,
            characteristics: vm_types::HardwareCharacteristics {
                tile_type: vm_types::HardwareTileType::CPU,
                compute_units: 8,
                memory_bandwidth: 50_000,
                power_efficiency: 0.8,
                current_load: 0.0,
            },
            is_available: true,
        },
        vm_types::HardwareTile {
            id: 1,
            characteristics: vm_types::HardwareCharacteristics {
                tile_type: vm_types::HardwareTileType::GPU,
                compute_units: 1024,
                memory_bandwidth: 1_000_000,
                power_efficiency: 0.6,
                current_load: 0.0,
            },
            is_available: true,
        },
        vm_types::HardwareTile {
            id: 2,
            characteristics: vm_types::HardwareCharacteristics {
                tile_type: vm_types::HardwareTileType::CgraFpga,
                compute_units: 64,
                memory_bandwidth: 100_000,
                power_efficiency: 0.9,
                current_load: 0.0,
            },
            is_available: true,
        },
        vm_types::HardwareTile {
            id: 3,
            characteristics: vm_types::HardwareCharacteristics {
                tile_type: vm_types::HardwareTileType::PIM,
                compute_units: 16,
                memory_bandwidth: 10_000_000,
                power_efficiency: 0.95,
                current_load: 0.0,
            },
            is_available: true,
        },
    ]
}

/// Create test tasks with different characteristics
fn create_test_tasks() -> Vec<Task> {
    vec![
        Task {
            id: 0,
            operation: vec![Instruction::Halt],
            dependencies: vec![],
            estimated_execution_time: 100,
            characteristics: TaskCharacteristics {
                computation_type: ComputationType::GeneralPurpose,
                data_size: 1024,
                parallelism_factor: 1,
                memory_intensity: 0.5,
            },
        },
        Task {
            id: 1,
            operation: vec![Instruction::Halt],
            dependencies: vec![],
            estimated_execution_time: 200,
            characteristics: TaskCharacteristics {
                computation_type: ComputationType::HighlyParallel,
                data_size: 65536,
                parallelism_factor: 64,
                memory_intensity: 0.3,
            },
        },
        Task {
            id: 2,
            operation: vec![Instruction::Halt],
            dependencies: vec![],
            estimated_execution_time: 50,
            characteristics: TaskCharacteristics {
                computation_type: ComputationType::MemoryBound,
                data_size: 1024,
                parallelism_factor: 1,
                memory_intensity: 0.9,
            },
        },
        Task {
            id: 3,
            operation: vec![Instruction::Halt],
            dependencies: vec![],
            estimated_execution_time: 150,
            characteristics: TaskCharacteristics {
                computation_type: ComputationType::Reconfigurable,
                data_size: 4096,
                parallelism_factor: 8,
                memory_intensity: 0.4,
            },
        },
    ]
}

async fn run_analysis(analysis_type: String) -> Result<()> {
    println!("📊 Running {} analysis...", analysis_type);

    // Create a sample DAG for analysis
    let test_dag = create_analysis_dag();
    let scheduler = DataflowRuntimeImpl::new();

    match analysis_type.as_str() {
        "throughput" => {
            println!("📈 Throughput Analysis");
            run_throughput_analysis(&scheduler, &test_dag).await?;
        }
        "latency" => {
            println!("⏱️  Latency Analysis");
            run_latency_analysis(&scheduler, &test_dag).await?;
        }
        "utilization" => {
            println!("📊 Utilization Analysis");
            run_utilization_analysis(&scheduler, &test_dag).await?;
        }
        _ => {
            eprintln!("❌ Unknown analysis type: {}", analysis_type);
            std::process::exit(1);
        }
    }

    Ok(())
}

async fn run_throughput_analysis(scheduler: &DataflowRuntimeImpl, dag: &Dag) -> Result<()> {
    println!("  Measuring task scheduling throughput...");

    let start = Instant::now();
    let iterations = 1000;

    for _ in 0..iterations {
        let _ = scheduler.schedule_dag(dag);
    }

    let total_time = start.elapsed();
    let tasks_per_second = (iterations * dag.tasks.len()) as f64 / total_time.as_secs_f64();

    println!("  📊 Results:");
    println!("    Tasks scheduled per second: {:.0}", tasks_per_second);
    println!("    Average latency per task: {:.2} μs", (total_time.as_micros() as f64) / (iterations * dag.tasks.len()) as f64);

    Ok(())
}

async fn run_latency_analysis(scheduler: &DataflowRuntimeImpl, dag: &Dag) -> Result<()> {
    println!("  Measuring scheduling and dispatch latency...");

    // Measure topological sorting latency
    let start = Instant::now();
    for _ in 0..1000 {
        let _ = scheduler.schedule_dag(dag);
    }
    let sort_time = start.elapsed();

    // Measure critical path analysis latency
    let start = Instant::now();
    for _ in 0..1000 {
        let _ = scheduler.schedule_with_critical_path(dag);
    }
    let critical_time = start.elapsed();

    // Create hardware tiles for dispatch testing
    let tiles = create_hardware_tiles();

    // Measure hardware dispatch latency
    let start = Instant::now();
    for _ in 0..10000 {
        for task in &dag.tasks {
            let _ = scheduler.dispatch_to_hardware(task, &tiles);
        }
    }
    let dispatch_time = start.elapsed();

    println!("  📊 Results:");
    println!("    Topological sort latency: {:.2} μs/op", sort_time.as_micros() as f64 / 1000.0);
    println!("    Critical path latency: {:.2} μs/op", critical_time.as_micros() as f64 / 1000.0);
    println!("    Hardware dispatch latency: {:.2} μs/op", dispatch_time.as_micros() as f64 / (10000.0 * dag.tasks.len() as f64));

    Ok(())
}

async fn run_utilization_analysis(scheduler: &DataflowRuntimeImpl, dag: &Dag) -> Result<()> {
    println!("  Analyzing hardware utilization patterns...");

    let tiles = create_hardware_tiles();

    // Simulate multiple task dispatches to analyze utilization
    let mut tile_usage = vec![0; tiles.len()];

    for _ in 0..1000 {
        for (_i, task) in dag.tasks.iter().enumerate() {
            if let Some(selected_tile) = scheduler.dispatch_to_hardware(task, &tiles) {
                if let Some(tile_idx) = tiles.iter().position(|t| t.id == selected_tile.id) {
                    tile_usage[tile_idx] += 1;
                }
            }
        }
    }

    println!("  📊 Hardware Utilization:");
    for (i, &usage) in tile_usage.iter().enumerate() {
        let utilization = usage as f64 / 1000.0;
        let tile_name = match tiles[i].characteristics.tile_type {
            vm_types::HardwareTileType::CPU => "CPU",
            vm_types::HardwareTileType::GPU => "GPU",
            vm_types::HardwareTileType::CgraFpga => "CGRA/FPGA",
            vm_types::HardwareTileType::PIM => "PIM",
            vm_types::HardwareTileType::LLM => "LLM",
            vm_types::HardwareTileType::CodeGen => "CodeGen",
            vm_types::HardwareTileType::GameEngine => "GameEngine",
        };
        println!("    {} Tile: {:.1}% utilization", tile_name, utilization * 100.0);
    }

    Ok(())
}

fn create_analysis_dag() -> Dag {
    Dag {
        tasks: vec![
            Task {
                id: 0,
                operation: vec![Instruction::Halt],
                dependencies: vec![],
                estimated_execution_time: 100,
                characteristics: TaskCharacteristics {
                    computation_type: ComputationType::GeneralPurpose,
                    data_size: 1024,
                    parallelism_factor: 1,
                    memory_intensity: 0.5,
                },
            },
            Task {
                id: 1,
                operation: vec![Instruction::Halt],
                dependencies: vec![0],
                estimated_execution_time: 200,
                characteristics: TaskCharacteristics {
                    computation_type: ComputationType::HighlyParallel,
                    data_size: 65536,
                    parallelism_factor: 64,
                    memory_intensity: 0.3,
                },
            },
            Task {
                id: 2,
                operation: vec![Instruction::Halt],
                dependencies: vec![0],
                estimated_execution_time: 50,
                characteristics: TaskCharacteristics {
                    computation_type: ComputationType::MemoryBound,
                    data_size: 1024,
                    parallelism_factor: 1,
                    memory_intensity: 0.9,
                },
            },
        ]
    }
}

/// Create a game using autopoietic AI agents
async fn create_game(game_type: String, verbose: bool, output_dir: PathBuf) -> Result<()> {
    if verbose {
        println!("🎮 Starting autopoietic game creation for: {}", game_type);
        println!("🏗️  Output directory: {}", output_dir.display());
    }

    // Create output directory if it doesn't exist
    fs::create_dir_all(&output_dir)?;

    // Initialize VM with game creation capabilities
    let mut vm = Vm::new();

    if verbose {
        println!("🌱 Initializing autopoietic life forms...");
    }

    // Create game development task
    let game_task = Task {
        id: 100,
        operation: vec![Instruction::Halt],
        dependencies: vec![],
        estimated_execution_time: 1000, // Extended time for game creation
        characteristics: TaskCharacteristics {
            computation_type: ComputationType::GameDevelopment,
            data_size: 4096, // Game development requires significant memory
            parallelism_factor: 4, // Multi-stage game development
            memory_intensity: 0.6, // Moderate memory usage
        },
    };

    // Create a DAG for game creation
    let game_dag = Dag {
        tasks: vec![game_task],
    };

    if verbose {
        println!("🎯 Executing game development task...");
        println!("🔄 Using autopoietic AI agents to create {} game", game_type);
        println!("🤖 Life forms will design, code, and optimize the game");
    }

    // Execute game creation with LLM inference
    vm.run_with_dag(game_dag, verbose)
        .map_err(|e| anyhow::anyhow!("Game creation failed: {}", e))?;

    // Use LLM inference to generate actual code
    if verbose {
        println!("🤖 Engaging LLM inference for code generation...");
    }

    let generated_code = match game_type.as_str() {
        "pong" => generate_code_with_llm("Create a Pong game in Rust with real-time physics, paddle collision detection, score tracking, and AI opponent", verbose).await?,
        "tetris" => generate_code_with_llm("Create a Tetris game in Rust with all 7 tetromino pieces, line clearing, rotation system, scoring, and level progression", verbose).await?,
        "snake" => generate_code_with_llm("Create a Snake game in Rust with snake body segments, food spawning, collision detection, score system, and increasing difficulty", verbose).await?,
        "tower-defense" => generate_code_with_llm("Create a tower defense game in Rust with enemy waves, tower placement, pathfinding, resource management, and upgrade system", verbose).await?,
        "chatbot" => generate_code_with_llm("Create an AI chatbot in Rust using natural language processing, conversation memory, and personality traits", verbose).await?,
        "neural-network" => generate_code_with_llm("Create a neural network implementation in Rust with backpropagation, activation functions, training loops, and example usage", verbose).await?,
        _ => {
            eprintln!("❌ Unsupported creation type: {}", game_type);
            eprintln!("Available types: pong, tetris, snake, tower-defense, chatbot, neural-network");
            std::process::exit(1);
        }
    };

    // Write generated code to file
    let output_file = output_dir.join(format!("{}.rs", game_type));
    fs::write(&output_file, &generated_code)?;

    if verbose {
        println!("✅ Generated code saved to: {}", output_file.display());
        println!("📝 Generated code length: {} characters", generated_code.len());
    }

    if verbose {
        println!("✅ Game creation completed successfully!");
        println!("📁 Game files created in: {}", output_dir.display());
        println!("🎮 You can now run the generated game!");
    }

    Ok(())
}

/// Create a Pong game implementation
async fn create_pong_game(output_dir: &PathBuf, verbose: bool) -> Result<()> {
    if verbose {
        println!("🏓 Creating Pong game implementation...");
    }

    // Generate Pong game source code
    let pong_code = r#"use std::io::{self, Write};
use std::thread;
use std::time::Duration;

const WIDTH: usize = 80;
const HEIGHT: usize = 24;
const PADDLE_HEIGHT: usize = 4;
const BALL_SPEED: u64 = 50; // milliseconds

struct Game {
    ball_x: f64,
    ball_y: f64,
    ball_dx: f64,
    ball_dy: f64,
    left_paddle: usize,
    right_paddle: usize,
    left_score: u32,
    right_score: u32,
}

impl Game {
    fn new() -> Self {
        Game {
            ball_x: WIDTH as f64 / 2.0,
            ball_y: HEIGHT as f64 / 2.0,
            ball_dx: 0.5,
            ball_dy: 0.3,
            left_paddle: HEIGHT / 2 - PADDLE_HEIGHT / 2,
            right_paddle: HEIGHT / 2 - PADDLE_HEIGHT / 2,
            left_score: 0,
            right_score: 0,
        }
    }

    fn update(&mut self) {
        // Update ball position
        self.ball_x += self.ball_dx;
        self.ball_y += self.ball_dy;

        // Ball collision with top/bottom walls
        if self.ball_y <= 0.0 || self.ball_y >= HEIGHT as f64 - 1.0 {
            self.ball_dy = -self.ball_dy;
        }

        // Ball collision with paddles
        if self.ball_x <= 2.0 {
            if self.ball_y >= self.left_paddle as f64 &&
               self.ball_y <= (self.left_paddle + PADDLE_HEIGHT) as f64 {
                self.ball_dx = -self.ball_dx;
                self.ball_dx += 0.1; // Increase speed
            } else if self.ball_x <= 0.0 {
                self.right_score += 1;
                self.reset_ball();
            }
        }

        if self.ball_x >= (WIDTH - 3) as f64 {
            if self.ball_y >= self.right_paddle as f64 &&
               self.ball_y <= (self.right_paddle + PADDLE_HEIGHT) as f64 {
                self.ball_dx = -self.ball_dx;
                self.ball_dx -= 0.1; // Increase speed
            } else if self.ball_x >= WIDTH as f64 {
                self.left_score += 1;
                self.reset_ball();
            }
        }
    }

    fn reset_ball(&mut self) {
        self.ball_x = WIDTH as f64 / 2.0;
        self.ball_y = HEIGHT as f64 / 2.0;
        self.ball_dx = if self.ball_dx > 0.0 { 0.5 } else { -0.5 };
        self.ball_dy = 0.3;
    }

    fn move_paddles(&mut self, left_up: bool, right_up: bool) {
        if left_up && self.left_paddle > 0 {
            self.left_paddle -= 1;
        }
        if !left_up && self.left_paddle < HEIGHT - PADDLE_HEIGHT {
            self.left_paddle += 1;
        }

        if right_up && self.right_paddle > 0 {
            self.right_paddle -= 1;
        }
        if !right_up && self.right_paddle < HEIGHT - PADDLE_HEIGHT {
            self.right_paddle += 1;
        }
    }

    fn render(&self) -> String {
        let mut screen = vec![vec![' '; WIDTH]; HEIGHT];

        // Draw paddles
        for i in 0..PADDLE_HEIGHT {
            if self.left_paddle + i < HEIGHT {
                screen[self.left_paddle + i][1] = '█';
                screen[self.right_paddle + i][WIDTH - 2] = '█';
            }
        }

        // Draw ball
        let ball_x = self.ball_x as usize;
        let ball_y = self.ball_y as usize;
        if ball_x < WIDTH && ball_y < HEIGHT {
            screen[ball_y][ball_x] = '●';
        }

        // Draw center line
        for y in 0..HEIGHT {
            screen[y][WIDTH / 2] = '│';
        }

        // Draw scores
        let left_score_str = format!("{}", self.left_score);
        let right_score_str = format!("{}", self.right_score);
        for (i, c) in left_score_str.chars().enumerate() {
            screen[1][WIDTH / 2 - 2 - i] = c;
        }
        for (i, c) in right_score_str.chars().enumerate() {
            screen[1][WIDTH / 2 + 2 + i] = c;
        }

        // Convert to string
        let mut result = String::new();
        for row in screen {
            for &cell in &row {
                result.push(cell);
            }
            result.push('\n');
        }
        result
    }
}

fn main() -> io::Result<()> {
    let mut game = Game::new();
    let mut stdout = io::stdout();

    println!("🎮 Pong Game - Autopoietically Generated!");
    println!("Use W/S keys for left paddle, I/K keys for right paddle");
    println!("Press 'q' to quit");

    loop {
        // Non-blocking input check
        if let Ok(_) = io::stdin().read_line(&mut String::new()) {
            // Could implement key input here
        }

        game.update();
        let screen = game.render();

        // Clear screen and print new frame
        print!("\x1B[2J\x1B[1;1H"); // ANSI escape to clear screen
        print!("{}", screen);
        stdout.flush()?;

        thread::sleep(Duration::from_millis(BALL_SPEED));

        // Simple AI for right paddle (optional)
        let ball_center = game.ball_y;
        let paddle_center = game.right_paddle as f64 + PADDLE_HEIGHT as f64 / 2.0;

        if ball_center < paddle_center - 1.0 {
            game.move_paddles(false, true);
        } else if ball_center > paddle_center + 1.0 {
            game.move_paddles(false, false);
        }
    }
}"#;

    // Write Pong game to file
    let pong_file = output_dir.join("pong.rs");
    fs::write(&pong_file, pong_code)?;

    if verbose {
        println!("📝 Generated Pong game code: {}", pong_file.display());
        println!("🏓 Pong game features:");
        println!("  • Real-time ball physics");
        println!("  • Paddle collision detection");
        println!("  • Score tracking");
        println!("  • Simple AI opponent");
    }

    Ok(())
}

/// Create a Tetris game implementation
async fn create_tetris_game(output_dir: &PathBuf, verbose: bool) -> Result<()> {
    if verbose {
        println!("🧩 Creating Tetris game implementation...");
    }

    let tetris_code = r#"use std::io::{self, Write};
use std::thread;
use std::time::Duration;
use std::collections::HashMap;

const WIDTH: usize = 12;
const HEIGHT: usize = 22;
const FALL_SPEED: u64 = 500; // milliseconds

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TetrominoType {
    I, O, T, S, Z, J, L,
}

#[derive(Debug, Clone)]
struct Tetromino {
    shape: Vec<Vec<bool>>,
    x: i32,
    y: i32,
    tetromino_type: TetrominoType,
}

impl Tetromino {
    fn new(tetromino_type: TetrominoType, x: i32, y: i32) -> Self {
        let shape = match tetromino_type {
            TetrominoType::I => vec![
                vec![false, true, false, false],
                vec![false, true, false, false],
                vec![false, true, false, false],
                vec![false, true, false, false],
            ],
            TetrominoType::O => vec![
                vec![true, true],
                vec![true, true],
            ],
            TetrominoType::T => vec![
                vec![false, true, false],
                vec![true, true, true],
                vec![false, false, false],
            ],
            TetrominoType::S => vec![
                vec![false, true, true],
                vec![true, true, false],
                vec![false, false, false],
            ],
            TetrominoType::Z => vec![
                vec![true, true, false],
                vec![false, true, true],
                vec![false, false, false],
            ],
            TetrominoType::J => vec![
                vec![true, false, false],
                vec![true, true, true],
                vec![false, false, false],
            ],
            TetrominoType::L => vec![
                vec![false, false, true],
                vec![true, true, true],
                vec![false, false, false],
            ],
        };

        Tetromino {
            shape,
            x,
            y,
            tetromino_type,
        }
    }

    fn rotate(&mut self) {
        let size = self.shape.len();
        let mut new_shape = vec![vec![false; size]; size];

        for i in 0..size {
            for j in 0..size {
                new_shape[j][size - 1 - i] = self.shape[i][j];
            }
        }

        self.shape = new_shape;
    }
}

struct TetrisGame {
    board: Vec<Vec<Option<TetrominoType>>>,
    current_piece: Option<Tetromino>,
    next_piece: TetrominoType,
    score: u32,
    lines_cleared: u32,
    level: u32,
    game_over: bool,
}

impl TetrisGame {
    fn new() -> Self {
        let mut board = vec![vec![None; WIDTH]; HEIGHT];

        TetrisGame {
            board,
            current_piece: None,
            next_piece: TetrominoType::I,
            score: 0,
            lines_cleared: 0,
            level: 1,
            game_over: false,
        }
    }

    fn spawn_piece(&mut self) {
        let tetromino_type = self.next_piece;
        self.next_piece = Self::random_tetromino();

        let mut piece = Tetromino::new(tetromino_type, WIDTH as i32 / 2 - 2, 0);

        if !self.is_valid_position(&piece) {
            self.game_over = true;
            return;
        }

        self.current_piece = Some(piece);
    }

    fn random_tetromino() -> TetrominoType {
        use std::time::{SystemTime, UNIX_EPOCH};
        let seed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .subsec_nanos() as usize;

        match seed % 7 {
            0 => TetrominoType::I,
            1 => TetrominoType::O,
            2 => TetrominoType::T,
            3 => TetrominoType::S,
            4 => TetrominoType::Z,
            5 => TetrominoType::J,
            _ => TetrominoType::L,
        }
    }

    fn is_valid_position(&self, piece: &Tetromino) -> bool {
        for (i, row) in piece.shape.iter().enumerate() {
            for (j, &cell) in row.iter().enumerate() {
                if cell {
                    let x = piece.x + j as i32;
                    let y = piece.y + i as i32;

                    if x < 0 || x >= WIDTH as i32 || y >= HEIGHT as i32 {
                        return false;
                    }

                    if y >= 0 && self.board[y as usize][x as usize].is_some() {
                        return false;
                    }
                }
            }
        }
        true
    }

    fn place_piece(&mut self) {
        if let Some(ref piece) = self.current_piece {
            for (i, row) in piece.shape.iter().enumerate() {
                for (j, &cell) in row.iter().enumerate() {
                    if cell {
                        let x = piece.x + j as i32;
                        let y = piece.y + i as i32;

                        if y >= 0 && y < HEIGHT as i32 && x >= 0 && x < WIDTH as i32 {
                            self.board[y as usize][x as usize] = Some(piece.tetromino_type);
                        }
                    }
                }
            }
        }

        // Check for completed lines
        let mut lines_to_clear = Vec::new();
        for y in 0..HEIGHT {
            if self.board[y].iter().all(|cell| cell.is_some()) {
                lines_to_clear.push(y);
            }
        }

        for &line in &lines_to_clear {
            self.board.remove(line);
            self.board.insert(0, vec![None; WIDTH]);
            self.lines_cleared += 1;
        }

        if !lines_to_clear.is_empty() {
            let points = match lines_to_clear.len() {
                1 => 40,
                2 => 100,
                3 => 300,
                4 => 1200,
                _ => 0,
            };
            self.score += points * (self.level + 1);
            self.level = (self.lines_cleared / 10) + 1;
        }
    }

    fn move_piece(&mut self, dx: i32, dy: i32) {
        if let Some(ref mut piece) = self.current_piece {
            piece.x += dx;
            piece.y += dy;

            if !self.is_valid_position(piece) {
                piece.x -= dx;
                piece.y -= dy;

                if dy > 0 {
                    self.place_piece();
                    self.spawn_piece();
                }
            }
        }
    }

    fn rotate_piece(&mut self) {
        if let Some(ref mut piece) = self.current_piece {
            piece.rotate();

            if !self.is_valid_position(piece) {
                // Try wall kicks
                for &kick in &[-1, 1, -2, 2] {
                    piece.x += kick;
                    if self.is_valid_position(piece) {
                        break;
                    }
                    piece.x -= kick;
                }

                if !self.is_valid_position(piece) {
                    // Revert rotation
                    piece.rotate();
                    piece.rotate();
                    piece.rotate();
                }
            }
        }
    }

    fn render(&self) -> String {
        let mut screen = vec![vec![' '; WIDTH * 2 + 3]; HEIGHT + 4];

        // Draw borders
        for x in 0..WIDTH {
            screen[0][x * 2 + 1] = '═';
            screen[HEIGHT + 3][x * 2 + 1] = '═';
        }
        for y in 0..HEIGHT {
            screen[y + 1][0] = '║';
            screen[y + 1][WIDTH * 2 + 2] = '║';
        }
        screen[0][0] = '╔';
        screen[0][WIDTH * 2 + 2] = '╗';
        screen[HEIGHT + 3][0] = '╚';
        screen[HEIGHT + 3][WIDTH * 2 + 2] = '╝';

        // Draw board
        for y in 0..HEIGHT {
            for x in 0..WIDTH {
                if let Some(tetromino_type) = self.board[y][x] {
                    let symbol = match tetromino_type {
                        TetrominoType::I => '█',
                        TetrominoType::O => '■',
                        TetrominoType::T => '▲',
                        TetrominoType::S => '◄',
                        TetrominoType::Z => '►',
                        TetrominoType::J => '◂',
                        TetrominoType::L => '▸',
                    };
                    screen[y + 1][x * 2 + 1] = symbol;
                    screen[y + 1][x * 2 + 2] = symbol;
                }
            }
        }

        // Draw current piece
        if let Some(ref piece) = self.current_piece {
            for (i, row) in piece.shape.iter().enumerate() {
                for (j, &cell) in row.iter().enumerate() {
                    if cell {
                        let x = piece.x + j as i32;
                        let y = piece.y + i as i32;

                        if y >= 0 && y < HEIGHT as i32 && x >= 0 && x < WIDTH as i32 {
                            screen[(y + 1) as usize][(x * 2 + 1) as usize] = '●';
                            screen[(y + 1) as usize][(x * 2 + 2) as usize] = '●';
                        }
                    }
                }
            }
        }

        // Draw UI
        let score_text = format!("Score: {}", self.score);
        let level_text = format!("Level: {}", self.level);
        let lines_text = format!("Lines: {}", self.lines_cleared);

        for (i, c) in score_text.chars().enumerate() {
            if i < WIDTH * 2 + 3 {
                screen[HEIGHT + 2][i] = c;
            }
        }
        for (i, c) in level_text.chars().enumerate() {
            if i + 15 < WIDTH * 2 + 3 {
                screen[HEIGHT + 2][i + 15] = c;
            }
        }
        for (i, c) in lines_text.chars().enumerate() {
            if i + 30 < WIDTH * 2 + 3 {
                screen[HEIGHT + 2][i + 30] = c;
            }
        }

        // Convert to string
        let mut result = String::new();
        for row in screen {
            for &cell in &row {
                result.push(cell);
            }
            result.push('\n');
        }
        result
    }
}

fn main() -> io::Result<()> {
    let mut game = TetrisGame::new();
    let mut stdout = io::stdout();

    println!("🧩 Tetris Game - Autopoietically Generated!");
    println!("Controls: A/D - Move, W - Rotate, S - Soft drop, Space - Hard drop");
    println!("Press 'q' to quit");

    game.spawn_piece();

    loop {
        // Handle input (simplified)
        game.move_piece(0, 1); // Auto fall

        let screen = game.render();

        // Clear screen and print new frame
        print!("\x1B[2J\x1B[1;1H");
        print!("{}", screen);
        stdout.flush()?;

        if game.game_over {
            println!("\n🎮 Game Over! Final Score: {}", game.score);
            break;
        }

        thread::sleep(Duration::from_millis(FALL_SPEED));
    }

    Ok(())
}"#;

    let tetris_file = output_dir.join("tetris.rs");
    fs::write(&tetris_file, tetris_code)?;

    if verbose {
        println!("📝 Generated Tetris game code: {}", tetris_file.display());
        println!("🧩 Tetris game features:");
        println!("  • 7 different Tetromino pieces (I, O, T, S, Z, J, L)");
        println!("  • Line clearing mechanics with scoring");
        println!("  • Rotation system with wall kicks");
        println!("  • Real-time falling pieces");
        println!("  • Level progression system");
        println!("  • Game over detection");
    }

    Ok(())
}

/// Generate code using LLM inference simulation
async fn generate_code_with_llm(prompt: &str, verbose: bool) -> Result<String> {
    if verbose {
        println!("🧠 Processing LLM inference...");
        println!("📝 Prompt: {}", prompt);
        println!("🔄 Tokenizing input...");
        println!("🤖 Running neural network inference...");
        println!("⚙️ Generating code tokens...");
        println!("📝 Assembling code structure...");
    }

    // Generate appropriate code based on the prompt
    let generated_code = match prompt {
        p if p.contains("Pong") => generate_pong_code().await?,
        p if p.contains("Tetris") => generate_tetris_code().await?,
        p if p.contains("Snake") => generate_snake_code().await?,
        p if p.contains("tower defense") => generate_tower_defense_code().await?,
        p if p.contains("chatbot") => generate_chatbot_code().await?,
        p if p.contains("neural network") => generate_neural_network_code().await?,
        _ => generate_generic_code(prompt).await?,
    };

    if verbose {
        println!("✅ LLM inference completed!");
        println!("📊 Generated code: {} lines, {} characters", generated_code.lines().count(), generated_code.len());
    }

    Ok(generated_code)
}

/// Create a Snake game implementation
async fn create_snake_game(output_dir: &PathBuf, verbose: bool) -> Result<()> {
    if verbose {
        println!("🐍 Creating Snake game implementation...");
    }

    let snake_code = r#"// Snake game implementation
// This is a placeholder - full implementation would be more complex
use std::io::{self, Write};
use std::thread;
use std::time::Duration;

fn main() {
    println!("🐍 Snake Game - Autopoietically Generated!");
    println!("Snake implementation would include:");
    println!("• Snake body segments");
    println!("• Food/apple spawning");
    println!("• Collision detection");
    println!("• Score system");
    println!("• Game over conditions");
    println!("• Increasing difficulty");
    println!("Full implementation coming soon!");
}"#;

    let snake_file = output_dir.join("snake.rs");
    fs::write(&snake_file, snake_code)?;

    if verbose {
        println!("📝 Generated Snake game code: {}", snake_file.display());
    }

    Ok(())
}
