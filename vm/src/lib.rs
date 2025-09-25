//! Merkle DAG: vm
//! This is the main library for the Digital Computing System VM.
//! It integrates all the other components into a cohesive system.

use execution_engine::ExecutionEngine;
use io_interface::IoInterface;
use memory_system::MemorySystem;
use virtual_hardware::ComputeTile;
use virtual_network::VirtualNetwork;

pub struct Vm {
    // execution_engine: Box<dyn ExecutionEngine>,
    // memory_system: Box<dyn MemorySystem>,
    // network: Box<dyn VirtualNetwork>,
    // io_interface: Box<dyn IoInterface>,
    // hardware_tiles: Vec<Box<dyn ComputeTile>>,
}

impl Vm {
    pub fn new() -> Self {
        Vm {}
    }

    pub fn run(&self) {
        println!("Starting VM...");
        // Main VM loop will go here.
        println!("VM finished.");
    }
}
