//! Merkle DAG: vm
//! This is the main library for the Digital Computing System VM.
//! It integrates all the other components into a cohesive system.

use memory_system::{MemorySystem, MemorySystemImpl};
use von_neumann_core::{VonNeumannCore, VonNeumannCoreImpl};

pub struct Vm {
    memory: MemorySystemImpl,
    core: VonNeumannCoreImpl,
}

impl Vm {
    pub fn new() -> Self {
        Vm {
            memory: MemorySystemImpl::new(1024), // 1KB memory
            core: VonNeumannCoreImpl::new(),
        }
    }

    pub fn run(&mut self) {
        println!("Starting VM...");
        println!("Memory size: {} bytes", self.memory.size());
        println!("Executing program on Von Neumann core...");

        self.core.run(&mut self.memory);

        println!("VM finished.");
    }
}
