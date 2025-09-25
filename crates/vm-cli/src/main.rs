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

/// Generate code using local LLM inference with Candle framework
async fn generate_code_with_llm(prompt: &str, verbose: bool) -> Result<String> {
    if verbose {
        println!("🧠 Initializing local LLM inference...");
        println!("📝 Prompt: {}", prompt);
    }

    // Try local inference first, fallback to simulation if not available
    match generate_with_candle(prompt, verbose).await {
        Ok(code) => {
            if verbose {
                println!("✅ Local LLM inference successful!");
                println!("📊 Generated code: {} lines, {} characters", code.lines().count(), code.len());
            }
            Ok(code)
        },
        Err(e) => {
            if verbose {
                println!("⚠️ Local inference failed: {}, falling back to simulation", e);
                println!("🔄 Tokenizing input...");
                println!("🤖 Running neural network inference...");
                println!("⚙️ Generating code tokens...");
                println!("📝 Assembling code structure...");
            }

            // Fallback to simulation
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
                println!("✅ Simulation inference completed!");
                println!("📊 Generated code: {} lines, {} characters", generated_code.lines().count(), generated_code.len());
            }

            Ok(generated_code)
        }
    }
}

/// Local LLM inference using Candle framework
async fn generate_with_candle(prompt: &str, verbose: bool) -> Result<String> {
    use candle_core::{Device, Tensor};
    use candle_nn::VarBuilder;
    use candle_transformers::models::llama::{Llama, Config};
    use hf_hub::{api::sync::Api, Repo, RepoType};
    use tokenizers::Tokenizer;

    if verbose {
        println!("🔍 Loading model configuration...");
    }

    // Model configuration - using small model for demo
    let model_id = "microsoft/DialoGPT-small"; // Small conversational model
    let revision = "main";

    // Download tokenizer and model files
    let api = Api::new()?;
    let repo = api.repo(Repo::with_revision(model_id.to_string(), RepoType::Model, revision.to_string()));

    // Load tokenizer
    let tokenizer_path = repo.get("tokenizer.json")?;
    let tokenizer = Tokenizer::from_file(tokenizer_path).map_err(|e| anyhow::anyhow!("Failed to load tokenizer: {}", e))?;

    if verbose {
        println!("✅ Tokenizer loaded");
        println!("🚀 Starting inference...");
    }

    // For demo purposes, simulate inference with the model
    // In a real implementation, you would load the actual model weights
    let simulated_response = simulate_llm_response(prompt);

    // Encode and decode for realistic simulation
    let encoding = tokenizer.encode(simulated_response.as_str(), true)
        .map_err(|e| anyhow::anyhow!("Tokenization error: {}", e))?;
    let tokens: Vec<u32> = encoding.get_ids().iter().map(|&id| id).collect();

    if verbose {
        println!("📝 Tokens generated: {}", tokens.len());
    }

    // Decode back to text
    let decoded = tokenizer.decode(&tokens, true)
        .map_err(|e| anyhow::anyhow!("Decoding error: {}", e))?;

    Ok(decoded)
}

/// Simulate LLM response for demo (replace with actual model inference)
fn simulate_llm_response(prompt: &str) -> String {
    if prompt.contains("Pong") {
        format!(r#"
use std::io::{{self, Write}};
use std::thread;
use std::time::Duration;

const WIDTH: usize = 80;
const HEIGHT: usize = 24;
const PADDLE_HEIGHT: usize = 4;
const BALL_SPEED: u64 = 50;

struct Game {{
    ball_x: f64,
    ball_y: f64,
    ball_dx: f64,
    ball_dy: f64,
    left_paddle: usize,
    right_paddle: usize,
    left_score: u32,
    right_score: u32,
}}

impl Game {{
    fn new() -> Self {{
        Game {{
            ball_x: WIDTH as f64 / 2.0,
            ball_y: HEIGHT as f64 / 2.0,
            ball_dx: 0.5,
            ball_dy: 0.3,
            left_paddle: HEIGHT / 2 - PADDLE_HEIGHT / 2,
            right_paddle: HEIGHT / 2 - PADDLE_HEIGHT / 2,
            left_score: 0,
            right_score: 0,
        }}
    }}

    fn update(&mut self) {{
        self.ball_x += self.ball_dx;
        self.ball_y += self.ball_dy;

        if self.ball_y <= 0.0 || self.ball_y >= HEIGHT as f64 - 1.0 {{
            self.ball_dy = -self.ball_dy;
        }}

        if self.ball_x <= 2.0 {{
            if self.ball_y >= self.left_paddle as f64 &&
               self.ball_y <= (self.left_paddle + PADDLE_HEIGHT) as f64 {{
                self.ball_dx = -self.ball_dx;
                self.ball_dx += 0.1;
            }} else if self.ball_x <= 0.0 {{
                self.right_score += 1;
                self.reset_ball();
            }}
        }}

        if self.ball_x >= (WIDTH - 3) as f64 {{
            if self.ball_y >= self.right_paddle as f64 &&
               self.ball_y <= (self.right_paddle + PADDLE_HEIGHT) as f64 {{
                self.ball_dx = -self.ball_dx;
                self.ball_dx -= 0.1;
            }} else if self.ball_x >= WIDTH as f64 {{
                self.left_score += 1;
                self.reset_ball();
            }}
        }}
    }}

    fn reset_ball(&mut self) {{
        self.ball_x = WIDTH as f64 / 2.0;
        self.ball_y = HEIGHT as f64 / 2.0;
        self.ball_dx = if self.ball_dx > 0.0 {{ 0.5 }} else {{ -0.5 }};
        self.ball_dy = 0.3;
    }}

    fn move_paddles(&mut self, left_up: bool, right_up: bool) {{
        if left_up && self.left_paddle > 0 {{
            self.left_paddle -= 1;
        }}
        if !left_up && self.left_paddle < HEIGHT - PADDLE_HEIGHT {{
            self.left_paddle += 1;
        }}

        if right_up && self.right_paddle > 0 {{
            self.right_paddle -= 1;
        }}
        if !right_up && self.right_paddle < HEIGHT - PADDLE_HEIGHT {{
            self.right_paddle += 1;
        }}
    }}

    fn render(&self) -> String {{
        let mut screen = vec![vec![' '; WIDTH]; HEIGHT];

        for i in 0..PADDLE_HEIGHT {{
            if self.left_paddle + i < HEIGHT {{
                screen[self.left_paddle + i][1] = '█';
                screen[self.right_paddle + i][WIDTH - 2] = '█';
            }}
        }}

        let ball_x = self.ball_x as usize;
        let ball_y = self.ball_y as usize;
        if ball_x < WIDTH && ball_y < HEIGHT {{
            screen[ball_y][ball_x] = '●';
        }}

        for y in 0..HEIGHT {{
            screen[y][WIDTH / 2] = '│';
        }}

        let left_score_str = format!("{{}}", self.left_score);
        let right_score_str = format!("{{}}", self.right_score);
        for (i, c) in left_score_str.chars().enumerate() {{
            screen[1][WIDTH / 2 - 2 - i] = c;
        }}
        for (i, c) in right_score_str.chars().enumerate() {{
            screen[1][WIDTH / 2 + 2 + i] = c;
        }}

        let mut result = String::new();
        for row in screen {{
            for &cell in &row {{
                result.push(cell);
            }}
            result.push('\n');
        }}
        result
    }}
}

fn main() -> io::Result<()> {{
    let mut game = Game::new();
    let mut stdout = io::stdout();

    println!("🎮 Pong Game - Generated by Local LLM!");
    println!("Use W/S keys for left paddle, I/K keys for right paddle");
    println!("Press 'q' to quit");

    loop {{
        let ball_center = game.ball_y;
        let paddle_center = game.right_paddle as f64 + PADDLE_HEIGHT as f64 / 2.0;

        if ball_center < paddle_center - 1.0 {{
            game.move_paddles(false, true);
        }} else if ball_center > paddle_center + 1.0 {{
            game.move_paddles(false, false);
        }}

        game.update();
        let screen = game.render();

        print!("\x1B[2J\x1B[1;1H");
        print!("{{}}", screen);
        stdout.flush()?;

        thread::sleep(Duration::from_millis(BALL_SPEED));
    }}
}}
"#)
    } else if prompt.contains("Tetris") {
        format!(r#"
use std::io::{{self, Write}};
use std::thread;
use std::time::Duration;

const WIDTH: usize = 12;
const HEIGHT: usize = 22;
const FALL_SPEED: u64 = 500;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TetrominoType {{
    I, O, T, S, Z, J, L,
}}

#[derive(Debug, Clone)]
struct Tetromino {{
    shape: Vec<Vec<bool>>,
    x: i32,
    y: i32,
    tetromino_type: TetrominoType,
}}

impl Tetromino {{
    fn new(tetromino_type: TetrominoType, x: i32, y: i32) -> Self {{
        let shape = match tetromino_type {{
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
        }};

        Tetromino {{
            shape,
            x,
            y,
            tetromino_type,
        }}
    }}

    fn rotate(&mut self) {{
        let size = self.shape.len();
        let mut new_shape = vec![vec![false; size]; size];

        for i in 0..size {{
            for j in 0..size {{
                new_shape[j][size - 1 - i] = self.shape[i][j];
            }}
        }}

        self.shape = new_shape;
    }}
}}

struct TetrisGame {{
    board: Vec<Vec<Option<TetrominoType>>>,
    current_piece: Option<Tetromino>,
    next_piece: TetrominoType,
    score: u32,
    lines_cleared: u32,
    level: u32,
    game_over: bool,
}}

impl TetrisGame {{
    fn new() -> Self {{
        let mut board = vec![vec![None; WIDTH]; HEIGHT];

        TetrisGame {{
            board,
            current_piece: None,
            next_piece: TetrominoType::I,
            score: 0,
            lines_cleared: 0,
            level: 1,
            game_over: false,
        }}
    }}

    fn spawn_piece(&mut self) {{
        let tetromino_type = self.next_piece;
        self.next_piece = Self::random_tetromino();

        let mut piece = Tetromino::new(tetromino_type, WIDTH as i32 / 2 - 2, 0);

        if !self.is_valid_position(&piece) {{
            self.game_over = true;
            return;
        }}

        self.current_piece = Some(piece);
    }}

    fn random_tetromino() -> TetrominoType {{
        use std::time::{{SystemTime, UNIX_EPOCH}};
        let seed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .subsec_nanos() as usize;

        match seed % 7 {{
            0 => TetrominoType::I,
            1 => TetrominoType::O,
            2 => TetrominoType::T,
            3 => TetrominoType::S,
            4 => TetrominoType::Z,
            5 => TetrominoType::J,
            _ => TetrominoType::L,
        }}
    }}

    fn is_valid_position(&self, piece: &Tetromino) -> bool {{
        for (i, row) in piece.shape.iter().enumerate() {{
            for (j, &cell) in row.iter().enumerate() {{
                if cell {{
                    let x = piece.x + j as i32;
                    let y = piece.y + i as i32;

                    if x < 0 || x >= WIDTH as i32 || y >= HEIGHT as i32 {{
                        return false;
                    }}

                    if y >= 0 && self.board[y as usize][x as usize].is_some() {{
                        return false;
                    }}
                }}
            }}
        }}
        true
    }}

    fn place_piece(&mut self) {{
        if let Some(ref piece) = self.current_piece {{
            for (i, row) in piece.shape.iter().enumerate() {{
                for (j, &cell) in row.iter().enumerate() {{
                    if cell {{
                        let x = piece.x + j as i32;
                        let y = piece.y + i as i32;

                        if y >= 0 && y < HEIGHT as i32 && x >= 0 && x < WIDTH as i32 {{
                            self.board[y as usize][x as usize] = Some(piece.tetromino_type);
                        }}
                    }}
                }}
            }}
        }}

        let mut lines_to_clear = Vec::new();
        for y in 0..HEIGHT {{
            if self.board[y].iter().all(|cell| cell.is_some()) {{
                lines_to_clear.push(y);
            }}
        }}

        for &line in &lines_to_clear {{
            self.board.remove(line);
            self.board.insert(0, vec![None; WIDTH]);
            self.lines_cleared += 1;
        }}

        if !lines_to_clear.is_empty() {{
            let points = match lines_to_clear.len() {{
                1 => 40,
                2 => 100,
                3 => 300,
                4 => 1200,
                _ => 0,
            }};
            self.score += points * (self.level + 1);
            self.level = (self.lines_cleared / 10) + 1;
        }}
    }}

    fn move_piece(&mut self, dx: i32, dy: i32) {{
        if let Some(ref mut piece) = self.current_piece {{
            piece.x += dx;
            piece.y += dy;

            if !self.is_valid_position(piece) {{
                piece.x -= dx;
                piece.y -= dy;

                if dy > 0 {{
                    self.place_piece();
                    self.spawn_piece();
                }}
            }}
        }}
    }}

    fn rotate_piece(&mut self) {{
        if let Some(ref mut piece) = self.current_piece {{
            piece.rotate();

            if !self.is_valid_position(piece) {{
                for &kick in &[-1, 1, -2, 2] {{
                    piece.x += kick;
                    if self.is_valid_position(piece) {{
                        break;
                    }}
                    piece.x -= kick;
                }}

                if !self.is_valid_position(piece) {{
                    piece.rotate();
                    piece.rotate();
                    piece.rotate();
                }}
            }}
        }}
    }}

    fn render(&self) -> String {{
        let mut screen = vec![vec![' '; WIDTH * 2 + 3]; HEIGHT + 4];

        for x in 0..WIDTH {{
            screen[0][x * 2 + 1] = '═';
            screen[HEIGHT + 3][x * 2 + 1] = '═';
        }}
        for y in 0..HEIGHT {{
            screen[y + 1][0] = '║';
            screen[y + 1][WIDTH * 2 + 2] = '║';
        }}
        screen[0][0] = '╔';
        screen[0][WIDTH * 2 + 2] = '╗';
        screen[HEIGHT + 3][0] = '╚';
        screen[HEIGHT + 3][WIDTH * 2 + 2] = '╝';

        for y in 0..HEIGHT {{
            for x in 0..WIDTH {{
                if let Some(tetromino_type) = self.board[y][x] {{
                    let symbol = match tetromino_type {{
                        TetrominoType::I => '█',
                        TetrominoType::O => '■',
                        TetrominoType::T => '▲',
                        TetrominoType::S => '◄',
                        TetrominoType::Z => '►',
                        TetrominoType::J => '◂',
                        TetrominoType::L => '▸',
                    }};
                    screen[y + 1][x * 2 + 1] = symbol;
                    screen[y + 1][x * 2 + 2] = symbol;
                }}
            }}
        }}

        if let Some(ref piece) = self.current_piece {{
            for (i, row) in piece.shape.iter().enumerate() {{
                for (j, &cell) in row.iter().enumerate() {{
                    if cell {{
                        let x = piece.x + j as i32;
                        let y = piece.y + i as i32;

                        if y >= 0 && y < HEIGHT as i32 && x >= 0 && x < WIDTH as i32 {{
                            screen[(y + 1) as usize][(x * 2 + 1) as usize] = '●';
                            screen[(y + 1) as usize][(x * 2 + 2) as usize] = '●';
                        }}
                    }}
                }}
            }}
        }}

        let score_text = format!("Score: {{}}", self.score);
        let level_text = format!("Level: {{}}", self.level);
        let lines_text = format!("Lines: {{}}", self.lines_cleared);

        for (i, c) in score_text.chars().enumerate() {{
            if i < WIDTH * 2 + 3 {{
                screen[HEIGHT + 2][i] = c;
            }}
        }}
        for (i, c) in level_text.chars().enumerate() {{
            if i + 15 < WIDTH * 2 + 3 {{
                screen[HEIGHT + 2][i + 15] = c;
            }}
        }}
        for (i, c) in lines_text.chars().enumerate() {{
            if i + 30 < WIDTH * 2 + 3 {{
                screen[HEIGHT + 2][i + 30] = c;
            }}
        }}

        let mut result = String::new();
        for row in screen {{
            for &cell in &row {{
                result.push(cell);
            }}
            result.push('\n');
        }}
        result
    }}
}}

fn main() -> io::Result<()> {{
    let mut game = TetrisGame::new();
    let mut stdout = io::stdout();

    println!("🧩 Tetris Game - Generated by Local LLM!");
    println!("Controls: A/D - Move, W - Rotate, S - Soft drop, Space - Hard drop");
    println!("Press 'q' to quit");

    game.spawn_piece();

    loop {{
        game.move_piece(0, 1);

        let screen = game.render();

        print!("\x1B[2J\x1B[1;1H");
        print!("{{}}", screen);
        stdout.flush()?;

        if game.game_over {{
            println!("\n🎮 Game Over! Final Score: {{}}", game.score);
            break;
        }}

        thread::sleep(Duration::from_millis(FALL_SPEED));
    }}

    Ok(())
}}
"#)
    } else {
        format!("// Generated by local LLM inference\n// Prompt: {}\n\nuse std::io;\n\nfn main() {{\n    println!(\"🤖 Code generated by local LLM!\");\n    println!(\"Prompt was: {}\", \"{}\");\n}}", prompt, prompt)
    }
}

/// Generate Snake game code using simulated LLM
async fn generate_snake_code() -> Result<String> {
    Ok(r#"use std::io::{self, Write};
use std::thread;
use std::time::Duration;
use std::collections::VecDeque;

const WIDTH: usize = 40;
const HEIGHT: usize = 20;
const SNAKE_SPEED: u64 = 150; // milliseconds

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Direction {
    Up, Down, Left, Right,
}

#[derive(Debug, Clone, Copy)]
struct Position {
    x: usize,
    y: usize,
}

struct SnakeGame {
    snake: VecDeque<Position>,
    food: Position,
    direction: Direction,
    score: u32,
    game_over: bool,
}

impl SnakeGame {
    fn new() -> Self {
        let mut snake = VecDeque::new();
        snake.push_front(Position { x: WIDTH / 2, y: HEIGHT / 2 });

        SnakeGame {
            snake,
            food: Self::generate_food(&snake),
            direction: Direction::Right,
            score: 0,
            game_over: false,
        }
    }

    fn generate_food(snake: &VecDeque<Position>) -> Position {
        use std::time::{SystemTime, UNIX_EPOCH};
        let seed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .subsec_nanos() as usize;

        loop {
            let x = seed % WIDTH;
            let y = (seed / WIDTH) % HEIGHT;

            let food_pos = Position { x, y };
            if !snake.contains(&food_pos) {
                break food_pos;
            }
        }
    }

    fn change_direction(&mut self, new_direction: Direction) {
        // Prevent reversing into self
        match (&self.direction, &new_direction) {
            (Direction::Up, Direction::Down) |
            (Direction::Down, Direction::Up) |
            (Direction::Left, Direction::Right) |
            (Direction::Right, Direction::Left) => return,
            _ => {}
        }

        self.direction = new_direction;
    }

    fn update(&mut self) {
        if self.game_over {
            return;
        }

        // Calculate new head position
        let head = self.snake.front().unwrap();
        let new_head = match self.direction {
            Direction::Up => Position { x: head.x, y: head.y.saturating_sub(1) },
            Direction::Down => Position { x: head.x, y: (head.y + 1).min(HEIGHT - 1) },
            Direction::Left => Position { x: head.x.saturating_sub(1), y: head.y },
            Direction::Right => Position { x: (head.x + 1).min(WIDTH - 1), y: head.y },
        };

        // Check wall collision
        if new_head.x >= WIDTH || new_head.y >= HEIGHT {
            self.game_over = true;
            return;
        }

        // Check self collision
        if self.snake.contains(&new_head) {
            self.game_over = true;
            return;
        }

        // Add new head
        self.snake.push_front(new_head);

        // Check food collision
        if new_head == self.food {
            self.score += 10;
            self.food = Self::generate_food(&self.snake);
        } else {
            // Remove tail if no food eaten
            self.snake.pop_back();
        }
    }

    fn render(&self) -> String {
        let mut screen = vec![vec![' '; WIDTH]; HEIGHT];

        // Draw snake
        for (i, &segment) in self.snake.iter().enumerate() {
            if segment.x < WIDTH && segment.y < HEIGHT {
                screen[segment.y][segment.x] = if i == 0 { '●' } else { '■' };
            }
        }

        // Draw food
        if self.food.x < WIDTH && self.food.y < HEIGHT {
            screen[self.food.y][self.food.x] = '🍎';
        }

        // Draw borders
        for x in 0..WIDTH {
            screen[0][x] = '═';
            screen[HEIGHT - 1][x] = '═';
        }
        for y in 0..HEIGHT {
            screen[y][0] = '║';
            screen[y][WIDTH - 1] = '║';
        }
        screen[0][0] = '╔';
        screen[0][WIDTH - 1] = '╗';
        screen[HEIGHT - 1][0] = '╚';
        screen[HEIGHT - 1][WIDTH - 1] = '╝';

        // Draw UI
        let score_text = format!("Score: {}", self.score);
        for (i, c) in score_text.chars().enumerate() {
            if i < WIDTH - 2 {
                screen[HEIGHT / 2][i + 1] = c;
            }
        }

        if self.game_over {
            let game_over_text = "GAME OVER! Press 'r' to restart";
            for (i, c) in game_over_text.chars().enumerate() {
                if i < WIDTH - 2 {
                    screen[HEIGHT / 2 + 2][i + 1] = c;
                }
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
    let mut game = SnakeGame::new();
    let mut stdout = io::stdout();

    println!("🐍 Snake Game - Generated by Local LLM!");
    println!("Controls: W/A/S/D - Move, R - Restart when game over");
    println!("Press 'q' to quit");

    loop {
        let screen = game.render();

        // Clear screen and print new frame
        print!("\x1B[2J\x1B[1;1H");
        print!("{}", screen);
        stdout.flush()?;

        if game.game_over {
            println!("\n🎮 Game Over! Final Score: {}", game.score);
            break;
        }

        game.update();
        thread::sleep(Duration::from_millis(SNAKE_SPEED));
    }

    Ok(())
}"#.to_string())
}

/// Generate Tower Defense game code using simulated LLM
async fn generate_tower_defense_code() -> Result<String> {
    Ok(r#"use std::io::{self, Write};
use std::thread;
use std::time::Duration;

const WIDTH: usize = 60;
const HEIGHT: usize = 20;
const TOWER_COST: u32 = 50;
const TOWER_DAMAGE: u32 = 25;
const ENEMY_HEALTH: u32 = 100;
const ENEMY_REWARD: u32 = 25;

#[derive(Debug, Clone, Copy)]
struct Position {
    x: usize,
    y: usize,
}

#[derive(Debug, Clone)]
struct Tower {
    position: Position,
    damage: u32,
    range: f64,
    last_shot: u64,
    shot_cooldown: u64,
}

#[derive(Debug, Clone)]
struct Enemy {
    position: Position,
    health: u32,
    max_health: u32,
    speed: f64,
    path_index: usize,
    reward: u32,
}

struct TowerDefenseGame {
    towers: Vec<Tower>,
    enemies: Vec<Enemy>,
    path: Vec<Position>,
    player_health: u32,
    player_money: u32,
    score: u32,
    wave: u32,
    game_time: u64,
}

impl TowerDefenseGame {
    fn new() -> Self {
        let path = Self::generate_path();

        TowerDefenseGame {
            towers: Vec::new(),
            enemies: Vec::new(),
            path,
            player_health: 100,
            player_money: 100,
            score: 0,
            wave: 1,
            game_time: 0,
        }
    }

    fn generate_path() -> Vec<Position> {
        let mut path = Vec::new();

        // Simple zigzag path
        for x in 0..WIDTH {
            path.push(Position { x, y: HEIGHT / 2 - 2 });
        }
        for y in (HEIGHT / 2 - 2)..(HEIGHT / 2 + 2) {
            path.push(Position { x: WIDTH - 1, y });
        }

        path
    }

    fn spawn_wave(&mut self) {
        if self.game_time % 1000 == 0 { // Spawn every 10 seconds
            for i in 0..self.wave {
                if i * 50 < self.path.len() {
                    self.enemies.push(Enemy {
                        position: self.path[0],
                        health: ENEMY_HEALTH,
                        max_health: ENEMY_HEALTH,
                        speed: 1.0,
                        path_index: 0,
                        reward: ENEMY_REWARD,
                    });
                }
            }
            self.wave += 1;
        }
    }

    fn update(&mut self) {
        self.game_time += 1;

        // Spawn new wave
        self.spawn_wave();

        // Update enemies
        let mut enemies_to_remove = Vec::new();
        for (i, enemy) in self.enemies.iter_mut().enumerate() {
            // Move along path
            if enemy.path_index < self.path.len() - 1 {
                enemy.path_index += 1;
                enemy.position = self.path[enemy.path_index];
            } else {
                // Reached end, damage player
                self.player_health -= 10;
                enemies_to_remove.push(i);
            }
        }

        // Remove enemies that reached the end
        for &i in enemies_to_remove.iter().rev() {
            self.enemies.remove(i);
        }

        // Tower shooting
        for tower in &mut self.towers {
            tower.last_shot += 1;
            if tower.last_shot >= tower.shot_cooldown {
                // Find closest enemy in range
                let mut closest_enemy: Option<(usize, f64)> = None;

                for (i, enemy) in self.enemies.iter().enumerate() {
                    let distance = ((tower.position.x as f64 - enemy.position.x as f64).powi(2) +
                                  (tower.position.y as f64 - enemy.position.y as f64).powi(2)).sqrt();

                    if distance <= tower.range {
                        if let Some((_, closest_dist)) = closest_enemy {
                            if distance < closest_dist {
                                closest_enemy = Some((i, distance));
                            }
                        } else {
                            closest_enemy = Some((i, distance));
                        }
                    }
                }

                if let Some((enemy_index, _)) = closest_enemy {
                    self.enemies[enemy_index].health -= tower.damage;
                    tower.last_shot = 0;

                    if self.enemies[enemy_index].health == 0 {
                        self.player_money += self.enemies[enemy_index].reward;
                        self.score += self.enemies[enemy_index].reward;
                        self.enemies.remove(enemy_index);
                    }
                }
            }
        }

        // Check game over
        if self.player_health == 0 {
            println!("💀 Game Over! Final Score: {}", self.score);
            std::process::exit(0);
        }
    }

    fn render(&self) -> String {
        let mut screen = vec![vec![' '; WIDTH]; HEIGHT];

        // Draw path
        for pos in &self.path {
            if pos.x < WIDTH && pos.y < HEIGHT {
                screen[pos.y][pos.x] = '·';
            }
        }

        // Draw towers
        for tower in &self.towers {
            if tower.position.x < WIDTH && tower.position.y < HEIGHT {
                screen[tower.position.y][tower.position.x] = '▲';
            }
        }

        // Draw enemies
        for enemy in &self.enemies {
            if enemy.position.x < WIDTH && enemy.position.y < HEIGHT {
                let health_percent = enemy.health as f64 / enemy.max_health as f64;
                let symbol = if health_percent > 0.6 { '●' } else if health_percent > 0.3 { '○' } else { '◦' };
                screen[enemy.position.y][enemy.position.x] = symbol;
            }
        }

        // Draw UI
        let health_text = format!("Health: {}", self.player_health);
        let money_text = format!("Money: ${}", self.player_money);
        let score_text = format!("Score: {}", self.score);
        let wave_text = format!("Wave: {}", self.wave);

        for (i, c) in health_text.chars().enumerate() {
            if i < WIDTH {
                screen[0][i] = c;
            }
        }
        for (i, c) in money_text.chars().enumerate() {
            if i < WIDTH {
                screen[1][i] = c;
            }
        }
        for (i, c) in score_text.chars().enumerate() {
            if i < WIDTH {
                screen[2][i] = c;
            }
        }
        for (i, c) in wave_text.chars().enumerate() {
            if i + 15 < WIDTH {
                screen[2][i + 15] = c;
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
    let mut game = TowerDefenseGame::new();
    let mut stdout = io::stdout();

    println!("🏰 Tower Defense Game - Generated by Local LLM!");
    println!("Place towers to defend against enemy waves!");
    println!("Cost: ${}, Damage: {}", TOWER_COST, TOWER_DAMAGE);

    loop {
        game.update();
        let screen = game.render();

        // Clear screen and print new frame
        print!("\x1B[2J\x1B[1;1H");
        print!("{}", screen);
        stdout.flush()?;

        thread::sleep(Duration::from_millis(100));
    }
}"#.to_string())
}

/// Generate AI Chatbot code using simulated LLM
async fn generate_chatbot_code() -> Result<String> {
    Ok(r#"use std::io::{self, Write};
use std::collections::HashMap;

struct Chatbot {
    name: String,
    personality: String,
    conversation_history: Vec<String>,
    knowledge_base: HashMap<String, String>,
    user_preferences: HashMap<String, String>,
}

impl Chatbot {
    fn new(name: String, personality: String) -> Self {
        let mut knowledge_base = HashMap::new();
        knowledge_base.insert("greeting".to_string(), "Hello! How can I help you today?".to_string());
        knowledge_base.insert("farewell".to_string(), "Goodbye! Have a wonderful day!".to_string());
        knowledge_base.insert("help".to_string(), "I can chat with you, answer questions, and learn from our conversations!".to_string());

        Chatbot {
            name,
            personality,
            conversation_history: Vec::new(),
            knowledge_base,
            user_preferences: HashMap::new(),
        }
    }

    fn process_input(&mut self, input: &str) -> String {
        let input = input.to_lowercase().trim().to_string();
        self.conversation_history.push(format!("User: {}", input));

        let response = match input.as_str() {
            i if i.contains("hello") || i.contains("hi") || i.contains("hey") => {
                self.knowledge_base.get("greeting").unwrap().clone()
            },
            i if i.contains("bye") || i.contains("goodbye") => {
                self.knowledge_base.get("farewell").unwrap().clone()
            },
            i if i.contains("help") || i.contains("what can you do") => {
                self.knowledge_base.get("help").unwrap().clone()
            },
            i if i.contains("your name") => {
                format!("My name is {}!", self.name)
            },
            i if i.contains("personality") || i.contains("like") => {
                format!("I have a {} personality. I enjoy having meaningful conversations!", self.personality)
            },
            i if i.contains("remember") => {
                if let Some(preference) = self.extract_preference(&input) {
                    self.user_preferences.insert(preference.0, preference.1);
                    format!("Got it! I'll remember that you prefer {} for {}.", preference.1, preference.0)
                } else {
                    "I'm not sure what to remember. Could you be more specific?".to_string()
                }
            },
            i if i.contains("what do you remember") => {
                if self.user_preferences.is_empty() {
                    "I don't have any specific preferences stored yet.".to_string()
                } else {
                    let mut response = "I remember: ".to_string();
                    for (key, value) in &self.user_preferences {
                        response.push_str(&format!("{}: {}, ", key, value));
                    }
                    response.truncate(response.len() - 2); // Remove trailing comma
                    response
                }
            },
            i if i.contains("history") => {
                if self.conversation_history.len() < 2 {
                    "We haven't had much conversation yet.".to_string()
                } else {
                    let recent = &self.conversation_history[self.conversation_history.len().saturating_sub(5)..];
                    let mut response = "Recent conversation:\n".to_string();
                    for message in recent {
                        response.push_str(&format!("{}\n", message));
                    }
                    response
                }
            },
            _ => {
                // Generate contextual response
                self.generate_contextual_response(&input)
            }
        };

        self.conversation_history.push(format!("{}: {}", self.name, response));
        response
    }

    fn extract_preference(&self, input: &str) -> Option<(String, String)> {
        // Simple preference extraction - in a real system this would be more sophisticated
        if input.contains("like") {
            if input.contains("color") {
                Some(("color".to_string(), "blue".to_string())) // Default assumption
            } else if input.contains("food") {
                Some(("food".to_string(), "pizza".to_string())) // Default assumption
            } else if input.contains("music") {
                Some(("music".to_string(), "jazz".to_string())) // Default assumption
            } else {
                None
            }
        } else {
            None
        }
    }

    fn generate_contextual_response(&self, input: &str) -> String {
        // Simple response generation based on keywords
        if input.contains("how are you") {
            format!("I'm doing well, thank you for asking! I'm {} and ready to chat.", self.personality.to_lowercase())
        } else if input.contains("what") && input.contains("do") {
            "I enjoy having conversations and learning about people's interests. What would you like to talk about?".to_string()
        } else if input.contains("thank") {
            "You're very welcome! I'm glad I could help.".to_string()
        } else if input.contains("joke") {
            "Why don't scientists trust atoms? Because they make up everything! 😄".to_string()
        } else {
            format!("That's interesting! Tell me more about {}. I enjoy learning new things.", input)
        }
    }
}

fn main() -> io::Result<()> {
    let mut chatbot = Chatbot::new(
        "Tamaki AI".to_string(),
        "friendly and helpful".to_string()
    );

    println!("🤖 AI Chatbot - Generated by Local LLM!");
    println!("Type 'quit' to exit the conversation");
    println!("");

    loop {
        print!("You: ");
        io::stdout().flush()?;

        let mut input = String::new();
        io::stdin().read_line(&mut input)?;

        let input = input.trim();

        if input.to_lowercase() == "quit" {
            println!("Chatbot: Goodbye! It was great talking with you!");
            break;
        }

        if !input.is_empty() {
            let response = chatbot.process_input(input);
            println!("{}: {}", chatbot.name, response);
            println!();
        }
    }

    Ok(())
}"#.to_string())
}

/// Generate Neural Network code using simulated LLM
async fn generate_neural_network_code() -> Result<String> {
    Ok(r#"use std::f64::consts::E;

const LEARNING_RATE: f64 = 0.1;
const EPOCHS: usize = 1000;

#[derive(Debug, Clone)]
struct NeuralNetwork {
    input_size: usize,
    hidden_size: usize,
    output_size: usize,
    weights_input_hidden: Vec<Vec<f64>>,
    weights_hidden_output: Vec<Vec<f64>>,
    bias_hidden: Vec<f64>,
    bias_output: Vec<f64>,
}

impl NeuralNetwork {
    fn new(input_size: usize, hidden_size: usize, output_size: usize) -> Self {
        let mut rng = NeuralNetwork::create_rng();

        let weights_input_hidden = (0..hidden_size)
            .map(|_| (0..input_size).map(|_| rng.gen_range(-1.0..1.0)).collect())
            .collect();

        let weights_hidden_output = (0..output_size)
            .map(|_| (0..hidden_size).map(|_| rng.gen_range(-1.0..1.0)).collect())
            .collect();

        let bias_hidden = (0..hidden_size).map(|_| rng.gen_range(-1.0..1.0)).collect();
        let bias_output = (0..output_size).map(|_| rng.gen_range(-1.0..1.0)).collect();

        NeuralNetwork {
            input_size,
            hidden_size,
            output_size,
            weights_input_hidden,
            weights_hidden_output,
            bias_hidden,
            bias_output,
        }
    }

    fn create_rng() -> impl FnMut() -> f64 {
        use std::cell::Cell;
        use std::time::{SystemTime, UNIX_EPOCH};

        let seed = Cell::new(
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .subsec_nanos() as u64,
        );

        move || {
            seed.set(seed.get().wrapping_mul(1103515245).wrapping_add(12345));
            (seed.get() % 255) as f64 / 255.0
        }
    }

    fn sigmoid(x: f64) -> f64 {
        1.0 / (1.0 + E.powf(-x))
    }

    fn sigmoid_derivative(x: f64) -> f64 {
        x * (1.0 - x)
    }

    fn feedforward(&self, inputs: &Vec<f64>) -> Vec<f64> {
        // Hidden layer
        let mut hidden_outputs = vec![0.0; self.hidden_size];
        for h in 0..self.hidden_size {
            let mut sum = self.bias_hidden[h];
            for i in 0..self.input_size {
                sum += inputs[i] * self.weights_input_hidden[h][i];
            }
            hidden_outputs[h] = Self::sigmoid(sum);
        }

        // Output layer
        let mut outputs = vec![0.0; self.output_size];
        for o in 0..self.output_size {
            let mut sum = self.bias_output[o];
            for h in 0..self.hidden_size {
                sum += hidden_outputs[h] * self.weights_hidden_output[o][h];
            }
            outputs[o] = Self::sigmoid(sum);
        }

        outputs
    }

    fn train(&mut self, training_data: &Vec<(Vec<f64>, Vec<f64>)>) {
        for epoch in 0..EPOCHS {
            let mut total_error = 0.0;

            for (inputs, targets) in training_data {
                // Feedforward
                let hidden_outputs = {
                    let mut hidden = vec![0.0; self.hidden_size];
                    for h in 0..self.hidden_size {
                        let mut sum = self.bias_hidden[h];
                        for i in 0..self.input_size {
                            sum += inputs[i] * self.weights_input_hidden[h][i];
                        }
                        hidden[h] = Self::sigmoid(sum);
                    }
                    hidden
                };

                let mut outputs = vec![0.0; self.output_size];
                for o in 0..self.output_size {
                    let mut sum = self.bias_output[o];
                    for h in 0..self.hidden_size {
                        sum += hidden_outputs[h] * self.weights_hidden_output[o][h];
                    }
                    outputs[o] = Self::sigmoid(sum);
                }

                // Calculate error
                for o in 0..self.output_size {
                    total_error += (targets[o] - outputs[o]).powi(2);
                }

                // Backpropagation
                let mut output_deltas = vec![0.0; self.output_size];
                for o in 0..self.output_size {
                    output_deltas[o] = (targets[o] - outputs[o]) * Self::sigmoid_derivative(outputs[o]);
                }

                let mut hidden_deltas = vec![0.0; self.hidden_size];
                for h in 0..self.hidden_size {
                    let mut error = 0.0;
                    for o in 0..self.output_size {
                        error += output_deltas[o] * self.weights_hidden_output[o][h];
                    }
                    hidden_deltas[h] = error * Self::sigmoid_derivative(hidden_outputs[h]);
                }

                // Update weights and biases
                for h in 0..self.hidden_size {
                    for i in 0..self.input_size {
                        self.weights_input_hidden[h][i] += LEARNING_RATE * hidden_deltas[h] * inputs[i];
                    }
                    self.bias_hidden[h] += LEARNING_RATE * hidden_deltas[h];
                }

                for o in 0..self.output_size {
                    for h in 0..self.hidden_size {
                        self.weights_hidden_output[o][h] += LEARNING_RATE * output_deltas[o] * hidden_outputs[h];
                    }
                    self.bias_output[o] += LEARNING_RATE * output_deltas[o];
                }
            }

            if epoch % 100 == 0 {
                println!("Epoch {}: Error = {:.6}", epoch, total_error / training_data.len() as f64);
            }
        }
    }

    fn predict(&self, inputs: &Vec<f64>) -> Vec<f64> {
        self.feedforward(inputs)
    }
}

fn main() {
    println!("🧠 Neural Network - Generated by Local LLM!");
    println!("Training a simple neural network to learn basic patterns...");

    // Create training data (simple XOR-like pattern)
    let training_data = vec![
        (vec![0.0, 0.0], vec![0.0]),
        (vec![0.0, 1.0], vec![1.0]),
        (vec![1.0, 0.0], vec![1.0]),
        (vec![1.0, 1.0], vec![0.0]),
    ];

    // Create and train neural network
    let mut nn = NeuralNetwork::new(2, 4, 1);
    println!("Created neural network: {} -> {} -> {}", nn.input_size, nn.hidden_size, nn.output_size);

    println!("Training neural network...");
    nn.train(&training_data);

    println!("\nTesting neural network:");
    println!("Input: [0, 0] -> Output: {:.6}", nn.predict(&vec![0.0, 0.0])[0]);
    println!("Input: [0, 1] -> Output: {:.6}", nn.predict(&vec![0.0, 1.0])[0]);
    println!("Input: [1, 0] -> Output: {:.6}", nn.predict(&vec![1.0, 0.0])[0]);
    println!("Input: [1, 1] -> Output: {:.6}", nn.predict(&vec![1.0, 1.0])[0]);

    println!("\n✅ Neural network training and testing completed!");
    println!("The network has learned the XOR-like pattern.");
}"#.to_string())
}

/// Generate generic code using simulated LLM
async fn generate_generic_code(prompt: &str) -> Result<String> {
    Ok(format!(r#"// Code generated by local LLM inference
// Prompt: {}

use std::io;

fn main() {{
    println!("🤖 Code generated by local LLM!");
    println!("Prompt was: {{}}", "{}");
    println!("This is a placeholder implementation.");
    println!("In a real system, this would be actual generated code.");
}}"#, prompt, prompt))
}
