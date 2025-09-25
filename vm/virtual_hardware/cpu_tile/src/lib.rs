// Merkle DAG: vm.VirtualHardware.CPU_Tile
use virtual_hardware::ComputeTile;
use vm_types::{Task, HardwareCharacteristics, HardwareTileType, Instruction};

pub struct CpuTile {
    characteristics: HardwareCharacteristics,
    current_load: f32,
    is_available: bool,
}

impl CpuTile {
    pub fn new(id: u32) -> Self {
        Self {
            characteristics: HardwareCharacteristics {
                tile_type: HardwareTileType::CPU,
                compute_units: 8,
                memory_bandwidth: 50_000_000_000, // 50 GB/s
                power_efficiency: 0.8,
                current_load: 0.0,
            },
            current_load: 0.0,
            is_available: true,
        }
    }

    /// Simulate CPU-specific task execution
    fn simulate_cpu_execution(&self, task: &Task) -> Result<Vec<u8>, String> {
        println!("CPU Tile executing task {} with {} instructions",
                task.id, task.operation.len());

        // Simulate execution time based on task characteristics
        let execution_factor = match task.characteristics.computation_type {
            vm_types::ComputationType::GeneralPurpose => 1.0,
            vm_types::ComputationType::HighlyParallel => 1.2, // CPU can handle but less efficiently
            vm_types::ComputationType::Reconfigurable => 1.5,
            vm_types::ComputationType::MemoryBound => 0.8, // CPU handles memory ops well
        };

        let simulated_cycles = (task.estimated_execution_time as f32 * execution_factor) as u64;

        // Generate pseudo-result based on task ID and operations
        let mut result = Vec::new();
        for i in 0..8 {
            result.push(((task.id * 10 + i as u64) % 256) as u8);
        }

        println!("CPU execution completed in {} cycles, result: {:?}", simulated_cycles, result);
        Ok(result)
    }
}

impl ComputeTile for CpuTile {
    fn execute_task(&mut self, task: &Task) -> Result<Vec<u8>, String> {
        if !self.is_available {
            return Err("CPU tile is not available".to_string());
        }

        // Update load before execution
        let task_load = (task.estimated_execution_time as f32 / 100.0).min(0.1);
        self.update_load((self.current_load + task_load).min(1.0));

        let result = self.simulate_cpu_execution(task)?;

        // Reduce load after execution (simulate completion)
        let new_load = (self.current_load - task_load).max(0.0);
        self.update_load(new_load);

        Ok(result)
    }

    fn get_characteristics(&self) -> &HardwareCharacteristics {
        &self.characteristics
    }

    fn get_tile_type(&self) -> HardwareTileType {
        HardwareTileType::CPU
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
