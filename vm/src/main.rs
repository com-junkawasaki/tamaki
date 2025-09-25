//! Merkle DAG: vm (main)
//! The main entry point for the VM executable.

use vm::Vm;

fn main() {
    let mut vm = Vm::new();
    vm.run();
}
