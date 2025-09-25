//! Merkle DAG: vm.types
//! This crate defines the core data structures used throughout the VM.

/// Represents a single instruction for the VonNeumannCore.
/// For simplicity, we'll define a simple RISC-like instruction set.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Instruction {
    /// Load value from memory address into register.
    Load { dest_reg: u8, addr: u64 },
    /// Store value from register to memory address.
    Store { src_reg: u8, addr: u64 },
    /// Add two source registers into a destination register.
    Add { dest_reg: u8, src1_reg: u8, src2_reg: u8 },
    /// Subtract second source register from first into a destination register.
    Sub { dest_reg: u8, src1_reg: u8, src2_reg: u8 },
    /// Jump to a new instruction pointer if register is zero.
    Jz { reg: u8, new_ip: u64 },
    /// Halt execution.
    Halt,
}

/// A unique identifier for a task in the dataflow graph.
pub type TaskId = u64;

/// Represents a single task in a Directed Acyclic Graph (DAG).
#[derive(Debug, Clone)]
pub struct Task {
    pub id: TaskId,
    /// The actual operation to be performed. This could be a sequence of instructions
    /// or a more abstract operation.
    pub operation: Vec<Instruction>,
    /// A list of `TaskId`s that must be completed before this task can start.
    pub dependencies: Vec<TaskId>,
    /// Estimated execution time in arbitrary time units.
    /// This is used for critical path analysis and scheduling.
    pub estimated_execution_time: u64,
}

/// Represents a full Directed Acyclic Graph of tasks.
#[derive(Debug, Clone)]
pub struct Dag {
    pub tasks: Vec<Task>,
}

/// Represents a data packet for the virtual network.
#[derive(Debug, Clone)]
pub struct Packet {
    pub source_tile_id: u32,
    pub dest_tile_id: u32,
    pub payload: Vec<u8>,
}

/// Represents an I/O request from the VM to the host.
#[derive(Debug, Clone)]
pub enum IoRequest {
    Read { path: String },
    Write { path: String, data: Vec<u8> },
}

/// A hash key for memoization cache, computed from task content.
pub type TaskHash = u64;

/// Represents cached computation results for memoization.
#[derive(Debug, Clone)]
pub struct CachedResult {
    pub task_hash: TaskHash,
    pub result_data: Vec<u8>,
    pub timestamp: u64,
}
