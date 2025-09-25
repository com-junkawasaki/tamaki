//! Merkle DAG: vm
//! This is the main library for the Digital Computing System VM.
//! It integrates all the other components into a cohesive system.

use memory_system::{MemorySystem, MemorySystemImpl};
use von_neumann_core::{VonNeumannCore, VonNeumannCoreImpl};
use dataflow_runtime::{DataflowRuntime, DataflowRuntimeImpl};
use vm_types::{Dag, Task, Instruction, TaskId, TaskCharacteristics, ComputationType, HardwareTile, HardwareCharacteristics, HardwareTileType};
use virtual_hardware::ComputeTile;
use cpu_tile::CpuTile;
use gpu_tile::GpuTile;
use cgra_fpga_tile::CgraFpgaTile;
use pim_tile::PimTile;

pub struct Vm {
    memory: MemorySystemImpl,
    core: VonNeumannCoreImpl,
    dataflow_runtime: DataflowRuntimeImpl,
    compute_tiles: Vec<Box<dyn ComputeTile>>,
}

impl Vm {
    pub fn new() -> Self {
        let compute_tiles = Self::create_compute_tiles();
        Vm {
            memory: MemorySystemImpl::new(1024), // 1KB memory
            core: VonNeumannCoreImpl::new(),
            dataflow_runtime: DataflowRuntimeImpl::new(),
            compute_tiles,
        }
    }

    pub fn run(&mut self) {
        println!("Starting VM...");
        println!("Memory size: {} bytes", self.memory.size());

        println!("\n=== Von Neumann Core Execution ===");
        self.core.run(&mut self.memory);

        println!("\n=== Dataflow Runtime Test ===");
        // Create a simple test DAG
        let test_dag = self.create_test_dag();
        match self.dataflow_runtime.schedule_dag(&test_dag) {
            Ok(execution_order) => {
                println!("DAG scheduling successful!");
                println!("Tasks will be executed in order: {:?}", execution_order);

                // Simulate task execution and cache results for memoization demo
                self.simulate_task_execution_and_cache(&test_dag, &execution_order);
            }
            Err(e) => {
                println!("DAG scheduling failed: {}", e);
            }
        }

        println!("\n=== Critical Path Scheduling Test ===");
        // Test critical path scheduling
        match self.dataflow_runtime.schedule_with_critical_path(&test_dag) {
            Ok(prioritized_order) => {
                println!("Critical path scheduling successful!");
                println!("Tasks will be executed in prioritized order: {:?}", prioritized_order);
            }
            Err(e) => {
                println!("Critical path scheduling failed: {}", e);
            }
        }

        println!("\n=== Memoization Test (Second Run) ===");
        // Test memoization by running the same DAG again
        let test_dag2 = self.create_test_dag();
        match self.dataflow_runtime.schedule_dag(&test_dag2) {
            Ok(execution_order) => {
                println!("Second DAG scheduling successful!");
                println!("Tasks to execute on second run: {:?}", execution_order);
                if execution_order.is_empty() {
                    println!("All tasks were found in cache - memoization working!");
                }
            }
            Err(e) => {
                println!("Second DAG scheduling failed: {}", e);
            }
        }

        println!("\n=== Hardware Dispatch Test ===");
        // Convert compute tiles to HardwareTile format for dispatch testing
        let hardware_tiles: Vec<HardwareTile> = self.compute_tiles.iter().enumerate().map(|(i, tile)| {
            HardwareTile {
                id: i as u32,
                characteristics: tile.get_characteristics().clone(),
                is_available: tile.is_available(),
            }
        }).collect();

        // Test hardware dispatch for each task
        for task in &test_dag.tasks {
            if let Some(selected_tile) = self.dataflow_runtime.dispatch_to_hardware(task, &hardware_tiles) {
                println!("Task {} dispatched to {} tile (ID: {})",
                        task.id,
                        match selected_tile.characteristics.tile_type {
                            HardwareTileType::CPU => "CPU",
                            HardwareTileType::GPU => "GPU",
                            HardwareTileType::CGRA_FPGA => "CGRA/FPGA",
                            HardwareTileType::PIM => "PIM",
                        },
                        selected_tile.id);
            } else {
                println!("Task {} could not be dispatched - no suitable hardware available", task.id);
            }
        }

        println!("\nVM finished.");
    }

    fn simulate_task_execution_and_cache(&mut self, dag: &Dag, execution_order: &[TaskId]) {
        println!("Simulating task execution and caching results...");

        for &task_id in execution_order {
            let task = dag.tasks.iter().find(|t| t.id == task_id).unwrap();

            // Generate pseudo-random result data based on task ID
            let result_data = vec![
                (task_id * 10) as u8,
                (task_id * 10 + 1) as u8,
                (task_id * 10 + 2) as u8,
                (task_id * 10 + 3) as u8
            ];

            // Store result in memoization cache using DataflowRuntime's method
            self.dataflow_runtime.cache_task_result(task, result_data.clone());
            println!("Simulated execution of task {}: result {:?}", task_id, result_data);
        }

        println!("Task execution simulation completed.");
    }

    fn create_test_dag(&self) -> Dag {
        // Create a simple DAG with dependencies:
        // Task 0: No dependencies
        // Task 1: Depends on Task 0
        // Task 2: Depends on Task 0
        // Task 3: Depends on Task 1 and Task 2

        let task0 = Task {
            id: 0,
            operation: vec![Instruction::Load { dest_reg: 0, addr: 0 }],
            dependencies: vec![],
            estimated_execution_time: 2, // Quick load operation
            characteristics: TaskCharacteristics {
                computation_type: ComputationType::MemoryBound,
                data_size: 64, // Small data load
                parallelism_factor: 1, // Sequential
                memory_intensity: 0.9, // Memory intensive
            },
        };

        let task1 = Task {
            id: 1,
            operation: vec![Instruction::Add { dest_reg: 1, src1_reg: 0, src2_reg: 0 }],
            dependencies: vec![0],
            estimated_execution_time: 1, // Fast arithmetic
            characteristics: TaskCharacteristics {
                computation_type: ComputationType::GeneralPurpose,
                data_size: 8, // Register operation
                parallelism_factor: 1, // Sequential
                memory_intensity: 0.1, // Compute intensive
            },
        };

        let task2 = Task {
            id: 2,
            operation: vec![Instruction::Sub { dest_reg: 2, src1_reg: 0, src2_reg: 0 }],
            dependencies: vec![0],
            estimated_execution_time: 3, // Slightly slower arithmetic (critical path)
            characteristics: TaskCharacteristics {
                computation_type: ComputationType::HighlyParallel,
                data_size: 1024, // Larger data for parallel processing
                parallelism_factor: 8, // Parallel computation
                memory_intensity: 0.3, // Balanced
            },
        };

        let task3 = Task {
            id: 3,
            operation: vec![Instruction::Store { src_reg: 1, addr: 1 }],
            dependencies: vec![1, 2],
            estimated_execution_time: 2, // Store operation
            characteristics: TaskCharacteristics {
                computation_type: ComputationType::MemoryBound,
                data_size: 64, // Small data store
                parallelism_factor: 1, // Sequential
                memory_intensity: 0.8, // Memory intensive
            },
        };

        Dag {
            tasks: vec![task0, task1, task2, task3],
        }
    }

    fn create_compute_tiles() -> Vec<Box<dyn ComputeTile>> {
        vec![
            // CPU Tile - General purpose
            Box::new(CpuTile::new(0)),
            // GPU Tile - High parallelism
            Box::new(GpuTile::new(1)),
            // CGRA/FPGA Tile - Reconfigurable
            Box::new(CgraFpgaTile::new(2)),
            // PIM Tile - Memory intensive
            Box::new(PimTile::new(3)),
        ]
    }
}
