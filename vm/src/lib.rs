//! Merkle DAG: vm
//! This is the main library for the Digital Computing System VM.
//! It integrates all the other components into a cohesive system.

use memory_system::{MemorySystem, MemorySystemImpl};
use von_neumann_core::{VonNeumannCore, VonNeumannCoreImpl};
use dataflow_runtime::{DataflowRuntime, DataflowRuntimeImpl};
use vm_types::{Dag, Task, Instruction, TaskId};

pub struct Vm {
    memory: MemorySystemImpl,
    core: VonNeumannCoreImpl,
    dataflow_runtime: DataflowRuntimeImpl,
}

impl Vm {
    pub fn new() -> Self {
        Vm {
            memory: MemorySystemImpl::new(1024), // 1KB memory
            core: VonNeumannCoreImpl::new(),
            dataflow_runtime: DataflowRuntimeImpl::new(),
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
            }
            Err(e) => {
                println!("DAG scheduling failed: {}", e);
            }
        }

        println!("\nVM finished.");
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
        };

        let task1 = Task {
            id: 1,
            operation: vec![Instruction::Add { dest_reg: 1, src1_reg: 0, src2_reg: 0 }],
            dependencies: vec![0],
        };

        let task2 = Task {
            id: 2,
            operation: vec![Instruction::Sub { dest_reg: 2, src1_reg: 0, src2_reg: 0 }],
            dependencies: vec![0],
        };

        let task3 = Task {
            id: 3,
            operation: vec![Instruction::Store { src_reg: 1, addr: 1 }],
            dependencies: vec![1, 2],
        };

        Dag {
            tasks: vec![task0, task1, task2, task3],
        }
    }
}
