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
        };

        let task1 = Task {
            id: 1,
            operation: vec![Instruction::Add { dest_reg: 1, src1_reg: 0, src2_reg: 0 }],
            dependencies: vec![0],
            estimated_execution_time: 1, // Fast arithmetic
        };

        let task2 = Task {
            id: 2,
            operation: vec![Instruction::Sub { dest_reg: 2, src1_reg: 0, src2_reg: 0 }],
            dependencies: vec![0],
            estimated_execution_time: 3, // Slightly slower arithmetic (critical path)
        };

        let task3 = Task {
            id: 3,
            operation: vec![Instruction::Store { src_reg: 1, addr: 1 }],
            dependencies: vec![1, 2],
            estimated_execution_time: 2, // Store operation
        };

        Dag {
            tasks: vec![task0, task1, task2, task3],
        }
    }
}
