use von_neumann_core::VonNeumannCore;
use dataflow_runtime::DataflowRuntime;
// Merkle DAG: vm.ExecutionEngine
// This trait defines the core interface for the execution engine.
pub trait ExecutionEngine {
    fn execute(&self);
}
pub struct ExecutionEngineImpl;
impl ExecutionEngine for ExecutionEngineImpl {
    fn execute(&self) {
        println!("Executing...");
    }
}
