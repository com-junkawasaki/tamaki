// Merkle DAG: vm.MemorySystem
// Defines the interface for the memory system.
pub trait MemorySystem {
    fn read(&self, address: u64) -> u8;
    fn write(&self, address: u64, value: u8);
}
pub struct MemorySystemImpl {
    memory: Vec<u8>,
}
impl MemorySystem for MemorySystemImpl {
    fn read(&self, address: u64) -> u8 {
        self.memory[address as usize]
    }
    fn write(&self, _address: u64, _value: u8) {
        // self.memory[address as usize] = value;
    }
}
