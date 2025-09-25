// Merkle DAG: vm.VirtualHardware.GPU_Tile
use virtual_hardware::ComputeTile;
use vm_types::{Task, HardwareCharacteristics, HardwareTileType};

pub struct GpuTile {
    characteristics: HardwareCharacteristics,
    current_load: f32,
    is_available: bool,
}

impl GpuTile {
    pub fn new(id: u32) -> Self {
        Self {
            characteristics: HardwareCharacteristics {
                tile_type: HardwareTileType::GPU,
                compute_units: 1024,
                memory_bandwidth: 1_000_000_000_000, // 1 TB/s
                power_efficiency: 0.6,
                current_load: 0.0,
            },
            current_load: 0.0,
            is_available: true,
        }
    }

    /// Simulate GPU-specific task execution
    fn simulate_gpu_execution(&self, task: &Task) -> Result<Vec<u8>, String> {
        println!("GPU Tile executing task {} (parallelism: {}, data size: {} bytes)",
                task.id, task.characteristics.parallelism_factor, task.characteristics.data_size);

        // GPU excels at highly parallel tasks
        let execution_factor = match task.characteristics.computation_type {
            vm_types::ComputationType::HighlyParallel => 0.3, // GPU specialty
            vm_types::ComputationType::GeneralPurpose => 1.5, // Not optimal for GPU
            vm_types::ComputationType::Reconfigurable => 1.0,
            vm_types::ComputationType::MemoryBound => 0.8,
        };

        // GPU benefits from high parallelism
        let parallelism_bonus = if task.characteristics.parallelism_factor > 1 {
            (task.characteristics.parallelism_factor as f32).sqrt() / 10.0
        } else {
            1.0
        };

        let simulated_cycles = ((task.estimated_execution_time as f32 * execution_factor) / parallelism_bonus) as u64;

        // GPU generates more data for parallel results
        let result_size = (task.characteristics.parallelism_factor * 4).max(8);
        let mut result = Vec::new();
        for i in 0..result_size {
            result.push(((task.id * 20 + i as u64) % 256) as u8);
        }

        println!("GPU execution completed in {} cycles with {} parallel units, result size: {}",
                simulated_cycles, task.characteristics.parallelism_factor, result.len());
        Ok(result)
    }
}

impl ComputeTile for GpuTile {
    fn execute_task(&mut self, task: &Task) -> Result<Vec<u8>, String> {
        if !self.is_available {
            return Err("GPU tile is not available".to_string());
        }

        // GPUs handle parallel tasks efficiently but have higher load impact
        let task_load = (task.estimated_execution_time as f32 / 50.0).min(0.2);
        self.update_load((self.current_load + task_load).min(1.0));

        let result = self.simulate_gpu_execution(task)?;

        // Reduce load after execution
        let new_load = (self.current_load - task_load).max(0.0);
        self.update_load(new_load);

        Ok(result)
    }

    fn get_characteristics(&self) -> &HardwareCharacteristics {
        &self.characteristics
    }

    fn get_tile_type(&self) -> HardwareTileType {
        HardwareTileType::GPU
    }

    fn is_available(&self) -> bool {
        self.is_available && self.current_load < 0.95 // GPUs can handle higher loads
    }

    fn get_current_load(&self) -> f32 {
        self.current_load
    }

    fn update_load(&mut self, new_load: f32) {
        self.current_load = new_load;
        self.characteristics.current_load = new_load;
    }
}
