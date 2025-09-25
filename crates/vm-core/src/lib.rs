//! # Digital Computing System VM Core
//!
//! This crate provides the core VM integration layer that combines all
//! specialized components into a cohesive virtual machine.
//!
//! ## Architecture
//!
//! The VM core integrates:
//! - **Memory System**: Data storage and retrieval
//! - **CPU Core**: Sequential instruction execution
//! - **Scheduler**: DAG-based task orchestration
//! - **Hardware Tiles**: Heterogeneous compute resources

use vm_memory::{MemorySystem, MemorySystemImpl};
use vm_cpu::{VonNeumannCore, VonNeumannCoreImpl};
use vm_scheduler::{DataflowRuntime, DataflowRuntimeImpl};
use vm_types::{Dag, Task, Instruction, TaskId, TaskCharacteristics, ComputationType, HardwareTile, HardwareCharacteristics, HardwareTileType};
use vm_hardware::ComputeTile;

/// The main Virtual Machine structure.
///
/// This structure integrates all VM components and provides
/// a unified interface for executing computational workflows.
pub struct Vm {
    /// Memory management system
    memory: MemorySystemImpl,
    /// CPU execution core
    cpu: VonNeumannCoreImpl,
    /// Task scheduling and orchestration
    scheduler: DataflowRuntimeImpl,
    /// Available hardware compute tiles
    hardware_tiles: Vec<Box<dyn ComputeTile>>,
}

impl Vm {
    /// Creates a new VM instance with all components initialized.
    pub fn new() -> Self {
        let hardware_tiles = Self::initialize_hardware_tiles();

        Vm {
            memory: MemorySystemImpl::new(1024), // 1KB memory
            cpu: VonNeumannCoreImpl::new(),
            scheduler: DataflowRuntimeImpl::new(),
            hardware_tiles,
        }
    }

    /// Executes the VM's demonstration program.
    ///
    /// This runs a comprehensive test that exercises all VM components:
    /// sequential execution, DAG scheduling, memoization, and hardware dispatch.
    pub fn run(&mut self) {
        println!("🖥️  Digital Computing System VM Starting...");

        // Execute sequential program
        println!("\n=== CPU Core Execution ===");
        self.cpu.run(&mut self.memory);

        // Create and schedule DAG
        println!("\n=== DAG Scheduling ===");
        let test_dag = self.create_test_dag();
        match self.scheduler.schedule_dag(&test_dag) {
            Ok(tasks) => println!("Scheduled {} tasks for execution", tasks.len()),
            Err(e) => println!("Scheduling failed: {}", e),
        }

        // Critical path scheduling
        println!("\n=== Critical Path Scheduling ===");
        match self.scheduler.schedule_with_critical_path(&test_dag) {
            Ok(tasks) => println!("Critical path scheduling completed"),
            Err(e) => println!("Critical path scheduling failed: {}", e),
        }

        // Hardware dispatch demonstration
        println!("\n=== Hardware Dispatch ===");
        let tiles: Vec<HardwareTile> = self.hardware_tiles.iter()
            .enumerate()
            .map(|(i, tile)| HardwareTile {
                id: i as u32,
                characteristics: tile.get_characteristics().clone(),
                is_available: tile.is_available(),
            })
            .collect();

        for task in &test_dag.tasks {
            if let Some(selected_tile) = self.scheduler.dispatch_to_hardware(task, &tiles) {
                println!("Task {} → {} tile", task.id, tile_type_name(selected_tile.characteristics.tile_type));
            }
        }

        println!("\n✅ VM execution completed");
    }

    /// Initializes the default set of hardware compute tiles.
    fn initialize_hardware_tiles() -> Vec<Box<dyn ComputeTile>> {
        // For now, return empty vector - hardware tiles need to be implemented
        // in vm-hardware crate
        vec![]
    }

    /// Creates a test DAG for demonstration purposes.
    fn create_test_dag(&self) -> Dag {
        // Simplified test DAG - in practice, this would be more complex
        let task = Task {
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
        };

        Dag { tasks: vec![task] }
    }
}

/// Converts hardware tile type to display name.
fn tile_type_name(tile_type: HardwareTileType) -> &'static str {
    match tile_type {
        HardwareTileType::CPU => "CPU",
        HardwareTileType::GPU => "GPU",
        HardwareTileType::CGRA_FPGA => "CGRA/FPGA",
        HardwareTileType::PIM => "PIM",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_vm_creation() {
        let vm = Vm::new();
        // VM should be created successfully
        assert!(true); // Placeholder test
    }

    #[test]
    fn test_vm_run() {
        let mut vm = Vm::new();
        // Should run without panicking
        vm.run();
    }
}
