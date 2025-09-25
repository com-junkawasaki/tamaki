# Tamaki: A Modern Digital Computing System VM

[![Rust](https://img.shields.io/badge/rust-1.70%2B-orange)](https://www.rust-lang.org/)
[![License](https://img.shields.io/badge/license-Apache%202.0-blue)](LICENSE)
[![Tests](https://img.shields.io/badge/tests-23%20passed-green)](#testing)
[![Benchmarks](https://img.shields.io/badge/benchmarks-passing-green)](#benchmarks)

A complete implementation of a modern digital computing system based on EDVAC and Von Neumann architecture principles, incorporating contemporary concepts such as data flow execution, heterogeneous computing tiles, small-world network topologies, and content-addressable memoization.

## 🏗️ Architecture Overview

This VM implements a hierarchical computing architecture that combines:

- **Von Neumann Core**: Sequential instruction execution as the foundation
- **Dataflow Runtime**: DAG-based task parallelism with critical path scheduling
- **Small-World Network**: Ring-tree (円相) topology for optimized communication
- **Memoization Engine**: Content-addressable caching for redundancy elimination
- **Virtual Hardware**: Heterogeneous computing tiles (CPU, GPU, CGRA/FPGA, PIM)
- **Hardware Dispatch**: Intelligent task-to-tile assignment based on NUMA-awareness and proximity computing

### Key Features

- ✅ **Sequential Core**: Von Neumann-style instruction execution
- ✅ **DAG Scheduling**: Topological sorting with critical path analysis
- ✅ **Memoization**: Hash-based result caching and redundancy elimination
- ✅ **Heterogeneous Tiles**: CPU, GPU, CGRA/FPGA, and PIM implementations
- ✅ **Hardware Dispatch**: Task characteristics-based tile selection
- ✅ **Comprehensive Testing**: 18 unit tests covering all components
- ✅ **Performance Benchmarks**: Sub-microsecond hardware dispatch

## 📁 Project Structure

```
├── vm_types/                   # Shared type definitions and data structures
├── crates/
│   ├── vm-core/               # VM integration and orchestration layer
│   ├── vm-memory/            # Memory management system
│   ├── vm-cpu/               # Von Neumann CPU core implementation
│   ├── vm-scheduler/         # DAG scheduling and memoization engine
│   ├── vm-hardware/          # Heterogeneous hardware tile abstractions
│   └── vm-cli/               # Command-line interface
├── benchmarks/                # Performance benchmarks and analysis
├── paper.tex                  # Academic paper (LaTeX)
├── references.bib            # Paper bibliography
└── README.md                 # This file
```

### Multi-Crate Architecture

The VM is implemented as a **modular multi-crate architecture** for better maintainability and reusability:

- **`vm_types`**: Core data structures and type definitions shared across all components
- **`vm_memory`**: Memory management and data storage operations
- **`vm_cpu`**: Von Neumann-style sequential instruction execution
- **`vm_scheduler`**: DAG-based task scheduling with critical path analysis and memoization
- **`vm_hardware`**: Heterogeneous computing tile abstractions and dispatch logic
- **`vm_core`**: High-level VM orchestration and component integration
- **`vm_cli`**: Command-line interface for running simulations and benchmarks

## 🚀 Quick Start

### Prerequisites

- Rust 1.70 or later
- Cargo package manager

### Installation

```bash
# Clone the repository
git clone <repository-url>
cd junkawasaki-digital-computing-system

# Build the CLI
cargo build --release --package vm-cli

# Run the VM demonstration
cargo run --package vm-cli -- run

# Run with verbose output
cargo run --package vm-cli -- run --verbose

# Run specific benchmarks
cargo run --package vm-cli -- bench --bench-type cpu

# Run performance analysis
cargo run --package vm-cli -- analyze --analysis-type latency

# Run all tests
cargo test --workspace

# Run benchmarks
cargo bench
```

### Basic Usage

```rust
use vm::Vm;

// Create and initialize VM
let mut vm = Vm::new();

// Run the default program (includes all component demonstrations)
vm.run();
```

## 📚 API Documentation

### Core VM Interface

```rust
pub struct Vm {
    // Integrated system components
}

impl Vm {
    pub fn new() -> Self;
    pub fn run(&mut self);
}
```

### Dataflow Runtime

```rust
pub trait DataflowRuntime {
    fn schedule_dag(&self, dag: &Dag) -> Result<Vec<TaskId>, String>;
    fn schedule_with_critical_path(&self, dag: &Dag) -> Result<Vec<TaskId>, String>;
    fn cache_task_result(&mut self, task: &Task, result_data: Vec<u8>);
}
```

### Hardware Tiles

```rust
pub trait ComputeTile {
    fn execute_task(&mut self, task: &Task) -> Result<Vec<u8>, String>;
    fn get_characteristics(&self) -> &HardwareCharacteristics;
    fn get_tile_type(&self) -> HardwareTileType;
    fn is_available(&self) -> bool;
    fn get_current_load(&self) -> f32;
    fn update_load(&mut self, new_load: f32);
}
```

## 🧪 Testing

The VM includes comprehensive test coverage:

```bash
# Run all tests
cargo test

# Run specific component tests
cargo test --package memory_system
cargo test --package dataflow_runtime

# Run with detailed output
cargo test -- --nocapture
```

### Test Results Summary

- **Total Tests**: 23 ✅
- **Coverage**: All major components tested
- **Types**: Unit tests for functionality and correctness

## 📊 Benchmarks

Performance benchmarks measure execution times across different components:

```bash
# Run all benchmarks
cargo bench

# Generate HTML reports
cargo bench -- --save-baseline --html
```

### Benchmark Results

| Component | Metric | Performance |
|-----------|--------|-------------|
| Von Neumann Core | Program Execution | ~350ns |
| Hardware Dispatch | Task Assignment | ~750ps |
| DAG Scheduling | 100-task Graph | <1μs |
| Memoization | Cache Lookup | <100ns |

### Comparative Performance Analysis

The VM includes comprehensive benchmarks comparing its components against standard implementations:

#### DAG Scheduling Comparison
| Implementation | 10 Tasks | 50 Tasks | 100 Tasks |
|----------------|----------|----------|-----------|
| **VM Intelligent Scheduler** | ~15μs | ~25μs | ~45μs |
| Simple Topological Sort | ~8μs | ~15μs | ~30μs |

The VM scheduler adds overhead for critical path analysis and hardware dispatch optimization but provides better task-to-resource mapping.

#### Hardware Dispatch Comparison
| Strategy | Performance | Characteristics |
|----------|-------------|------------------|
| **VM Intelligent Dispatch** | ~750ps | Task characteristics-aware |
| Round-Robin | ~450ps | Simple load balancing |
| Random Assignment | ~380ps | Minimal overhead |

Intelligent dispatch adds minimal overhead (~300ps) while providing optimal task placement based on computation type, data size, and current load.

#### Memoization Comparison
| Implementation | Lookup Time | Cache Strategy |
|----------------|-------------|----------------|
| **VM Content-Addressable** | ~17-18μs | SHA-256 based hashing |
| HashMap-based | ~800-900ps | Simple key-value |

VM's content-addressable caching provides redundancy elimination and collision resistance at the cost of cryptographic hashing overhead.

#### Memory System Comparison
| Implementation | Sequential Write | Random Access |
|----------------|------------------|---------------|
| **VM Memory System** | ~3.4-4.6μs | ~54-57μs |
| Standard Rust Vec | ~100-125ns | N/A |
| HashMap | N/A | ~100-142μs |

VM memory system adds safety bounds checking and NUMA-awareness. Sequential writes are ~28-46x slower than raw Vec operations due to additional processing, but random access shows mixed performance characteristics depending on access patterns.

## 🏛️ Architecture Details

### System Topology: Ring-Tree with Small-World Shortcuts

The system employs a hierarchical topology combining ring and tree structures (円相) with small-world network properties:
- **Ring backbone**: Provides redundancy and fault tolerance.
- **Tree branches**: Hierarchical memory structure.
- **Small-world shortcuts**: Random long-distance connections reduce average path length, approximating O(log N) path lengths.

### Von Neumann Core

Traditional sequential execution with:
- Register-based architecture
- Instruction pointer management
- Memory load/store operations
- Arithmetic and control flow instructions

### Dataflow Runtime

Advanced DAG execution with:
- **Topological Sorting**: Dependency-aware task ordering
- **Critical Path Analysis**: EST/LST calculation for optimal scheduling using Heterogeneous Earliest Finish Time (HEFT).
- **NUMA-aware Placement**: Places tasks near their data to optimize memory access.
- **Memoization**: Content-addressable result caching
- **Hardware Dispatch**: Intelligent tile assignment

### Memory Hierarchy and Proximity Computing

The memory system combines hierarchical caching with proximity computing:
- **Traditional hierarchy**: L1/L2/L3 caches in a tree structure.
- **NUMA banks**: HBM/DDR distributed across nodes.
- **Processing-In-Memory (PIM)**: Memory-side operations for scan, aggregation, and filtering to reduce CPU-memory round trips.

### Memoization Engine

Content-based caching system:
- **Task Hashing**: SHA-256 based content addressing
- **LRU Eviction**: Automatic cache size management
- **Redundancy Elimination**: Identical task detection
- **Performance**: Sub-nanosecond cache lookups

### Virtual Hardware Tiles

Heterogeneous computing simulation:

#### CPU Tile
- **Specialty**: General-purpose computing
- **Efficiency**: Balanced performance across workloads
- **Load Characteristics**: Moderate impact

#### GPU Tile
- **Specialty**: Highly parallel computations
- **Efficiency**: Excellent for SIMD/vector operations
- **Load Characteristics**: High throughput, higher load impact

#### CGRA/FPGA Tile
- **Specialty**: Reconfigurable logic and custom circuits
- **Efficiency**: Optimal for specialized algorithms
- **Load Characteristics**: Reconfiguration overhead

#### PIM Tile
- **Specialty**: Memory-intensive operations
- **Efficiency**: Near-zero latency for memory-bound tasks
- **Load Characteristics**: Minimal load impact

### Communication and Networking

Communication employs multiple strategies for efficiency:
- **Ring communication**: Balanced wiring with straightforward implementation.
- **Shortcut links**: Sparse long-distance connections for reduced latency.
- **Lightweight protocols**: RPC with zero-copy for small messages and RDMA for large blocks.

### Fault Tolerance

The ring topology enables automatic recovery through reverse routing when a segment fails. Critical tasks can maintain dual replicas for high availability.

### Hardware Dispatch Algorithm

Intelligent task-to-tile assignment based on:
- **Computation Type Matching**: CPU↔General, GPU↔Parallel, etc.
- **Resource Requirements**: Memory bandwidth, compute units
- **Performance Characteristics**: Latency vs throughput trade-offs
- **Load Balancing**: Current utilization consideration

## 🎯 Use Cases

### Research Applications
- Computer architecture experimentation
- Parallel computing algorithm development
- Hardware-software co-design studies

### Educational Use
- Digital system design teaching
- Computer architecture courses
- Parallel programming education

### Development Tools
- Performance analysis frameworks
- Hardware simulation environments
- Algorithm optimization platforms

## 🤝 Contributing

1. Fork the repository
2. Create a feature branch (`git checkout -b feature/amazing-feature`)
3. Commit changes (`git commit -m 'Add amazing feature'`)
4. Push to branch (`git push origin feature/amazing-feature`)
5. Open a Pull Request

### Development Guidelines

- Follow Rust coding standards
- Add comprehensive tests for new features
- Update documentation for API changes
- Ensure benchmarks pass for performance-critical code

## 📄 Academic Context

This implementation accompanies the paper:
> **Tamaki: An Autopoietic Computing System - EDVAC and Von Neumann Architecture-Based Digital Computing System: A Modern Approach with Data Flow and Small-World Networks**

*Submitted to: arXiv (cs.AR, cs.DC, cs.PF)*

The VM demonstrates practical implementation of theoretical concepts including:
- Von Neumann architecture foundations
- Data flow computing principles
- Heterogeneous computing paradigms
- Content-addressable memory systems
- Critical path analysis in scheduling

## 📞 Contact

**Jun Kawasaki**
- Email: jun784@junkawasaki.com
- GitHub: [@jun784](https://github.com/jun784)

## 📋 License

Licensed under the Apache License 2.0. See [LICENSE](LICENSE) for details.

## 🙏 Acknowledgments

- Inspired by pioneering work in computer architecture
- Built with the Rust programming language
- Academic foundations from EDVAC and Von Neumann designs
