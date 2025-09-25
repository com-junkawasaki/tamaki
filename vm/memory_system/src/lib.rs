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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_memory_creation() {
        let mem = MemorySystemImpl::new(1024);
        assert_eq!(mem.size(), 1024);
    }

    #[test]
    fn test_memory_read_write() {
        let mut mem = MemorySystemImpl::new(1024);

        // Test initial state (should be zeros)
        assert_eq!(mem.read(0), 0);
        assert_eq!(mem.read(100), 0);

        // Test writing and reading back
        mem.write(50, 42);
        assert_eq!(mem.read(50), 42);

        // Test multiple writes
        mem.write(100, 255);
        mem.write(200, 128);
        assert_eq!(mem.read(100), 255);
        assert_eq!(mem.read(200), 128);
        assert_eq!(mem.read(50), 42); // Other locations unchanged
    }

    #[test]
    fn test_memory_bounds_checking() {
        let mut mem = MemorySystemImpl::new(100);

        // Writing within bounds
        mem.write(99, 123);
        assert_eq!(mem.read(99), 123);

        // Writing out of bounds (should not panic, just ignored)
        mem.write(100, 255); // One past the end
        mem.write(1000, 255); // Way out of bounds

        // Reading out of bounds should return 0
        assert_eq!(mem.read(100), 0);
        assert_eq!(mem.read(1000), 0);
    }

    #[test]
    fn test_memory_byte_operations() {
        let mut mem = MemorySystemImpl::new(10);

        // Test all byte values
        for i in 0..=255u8 {
            mem.write(i as u64 % 10, i);
            assert_eq!(mem.read(i as u64 % 10), i);
        }
    }
}
