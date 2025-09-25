// Merkle DAG: vm.ExecutionEngine.VonNeumannCore
// Defines the interface for a sequential, Von Neumann-style execution core.
pub trait VonNeumannCore {
    fn fetch_decode_execute(&self);
}
pub struct VonNeumannCoreImpl;
impl VonNeumannCore for VonNeumannCoreImpl {
    fn fetch_decode_execute(&self) {
        println!("Von Neumann core cycle.");
    }
}
