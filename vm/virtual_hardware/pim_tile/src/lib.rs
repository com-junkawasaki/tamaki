// Merkle DAG: vm.VirtualHardware.PIM_Tile
use virtual_hardware::ComputeTile;
use vm_types::{Task, HardwareCharacteristics, HardwareTileType};

pub struct PimTile {
    characteristics: HardwareCharacteristics,
    current_load: f32,
    is_available: bool,
    // PIM specific: integrated memory state
    integrated_memory: Vec<u8>,
}

impl PimTile {
    pub fn new(id: u32) -> Self {
        Self {
            characteristics: HardwareCharacteristics {
                tile_type: HardwareTileType::PIM,
                compute_units: 16,
                memory_bandwidth: 2_000_000_000_000, // 2 TB/s (extremely high for PIM)
                power_efficiency: 0.7,
                current_load: 0.0,
            },
            current_load: 0.0,
            is_available: true,
            integrated_memory: vec![0; 1024 * 1024], // 1MB integrated memory
        }
    }

    /// Simulate PIM-specific task execution with memory-integrated processing
    fn simulate_pim_execution(&mut self, task: &Task) -> Result<Vec<u8>, String> {
        println!("PIM Tile executing task {} (memory-integrated processing, {} bytes data)",
                task.id, task.characteristics.data_size);

        // PIM excels at memory-bound tasks
        let execution_factor = match task.characteristics.computation_type {
            vm_types::ComputationType::MemoryBound => 0.1, // PIM specialty - near-zero latency
            vm_types::ComputationType::GeneralPurpose => 1.0,
            vm_types::ComputationType::HighlyParallel => 0.7,
            vm_types::ComputationType::Reconfigurable => 1.1,
        };

        // PIM benefits greatly from memory-intensive operations
        let memory_intensity_bonus = if task.characteristics.memory_intensity > 0.5 {
            task.characteristics.memory_intensity * 5.0 // Significant speedup for memory-bound tasks
        } else {
            1.0
        };

        let simulated_cycles = ((task.estimated_execution_time as f32 * execution_factor) / memory_intensity_bonus) as u64;

        // Simulate in-memory processing by modifying integrated memory
        let start_addr = (task.id as usize * 32) % self.integrated_memory.len();
        let end_addr = (start_addr + 32).min(self.integrated_memory.len());

        for i in start_addr..end_addr {
            self.integrated_memory[i] = ((task.id + i as u64) % 256) as u8;
        }

        // Generate result from processed memory
        let mut result = Vec::new();
        for i in 0..32 {
            let addr = (start_addr + i) % self.integrated_memory.len();
            result.push(self.integrated_memory[addr]);
        }

        println!("PIM execution completed in {} cycles (memory intensity: {:.2}), integrated memory processed: {} bytes",
                simulated_cycles, task.characteristics.memory_intensity, end_addr - start_addr);
        Ok(result)
    }
}

impl ComputeTile for PimTile {
    fn execute_task(&mut self, task: &Task) -> Result<Vec<u8>, String> {
        if !self.is_available {
            return Err("PIM tile is not available".to_string());
        }

        // PIM has very low load impact due to memory-integrated processing
        let task_load = (task.estimated_execution_time as f32 / 500.0).min(0.02); // Minimal load
        self.update_load((self.current_load + task_load).min(1.0));

        let result = self.simulate_pim_execution(task)?;

        // Reduce load after execution
        let new_load = (self.current_load - task_load).max(0.0);
        self.update_load(new_load);

        Ok(result)
    }

    fn get_characteristics(&self) -> &HardwareCharacteristics {
        &self.characteristics
    }

    fn get_tile_type(&self) -> HardwareTileType {
        HardwareTileType::PIM
    }

    fn is_available(&self) -> bool {
        self.is_available && self.current_load < 0.9
    }

    fn get_current_load(&self) -> f32 {
        self.current_load
    }

    fn update_load(&mut self, new_load: f32) {
        self.current_load = new_load;
        self.characteristics.current_load = new_load;
    }
}
