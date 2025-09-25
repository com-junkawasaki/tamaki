// Merkle DAG: vm.MemorySystem
// Defines the interface for the memory system.
pub trait MemorySystem {
    fn read(&self, address: u64) -> u8;
    fn write(&mut self, address: u64, value: u8);
    fn size(&self) -> usize;
}
pub struct MemorySystemImpl {
    memory: Vec<u8>,
}

impl MemorySystemImpl {
    /// Creates a new memory system with a given size in bytes.
    pub fn new(size: usize) -> Self {
        Self {
            memory: vec![0; size],
        }
    }
}

impl MemorySystem for MemorySystemImpl {
    fn read(&self, address: u64) -> u8 {
        // Basic bounds checking
        self.memory.get(address as usize).copied().unwrap_or(0)
    }

    fn write(&mut self, address: u64, value: u8) {
        if let Some(mem) = self.memory.get_mut(address as usize) {
            *mem = value;
        }
    }

    fn size(&self) -> usize {
        self.memory.len()
    }
}
