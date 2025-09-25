// Merkle DAG: vm.VirtualHardware.CGRA_FPGA_Tile
use virtual_hardware::ComputeTile;
use vm_types::{Task, HardwareCharacteristics, HardwareTileType};

pub struct CgraFpgaTile {
    characteristics: HardwareCharacteristics,
    current_load: f32,
    is_available: bool,
    // CGRA/FPGA specific: reconfiguration state
    reconfiguration_overhead: u64,
}

impl CgraFpgaTile {
    pub fn new(id: u32) -> Self {
        Self {
            characteristics: HardwareCharacteristics {
                tile_type: HardwareTileType::CGRA_FPGA,
                compute_units: 64,
                memory_bandwidth: 100_000_000_000, // 100 GB/s
                power_efficiency: 0.9,
                current_load: 0.0,
            },
            current_load: 0.0,
            is_available: true,
            reconfiguration_overhead: 1000, // Initial reconfiguration cost
        }
    }

    /// Simulate CGRA/FPGA-specific task execution with reconfiguration
    fn simulate_cgra_execution(&self, task: &Task) -> Result<Vec<u8>, String> {
        println!("CGRA/FPGA Tile executing task {} (reconfigurable logic)",
                task.id);

        // CGRA/FPGA excels at reconfigurable tasks
        let execution_factor = match task.characteristics.computation_type {
            vm_types::ComputationType::Reconfigurable => 0.2, // FPGA specialty
            vm_types::ComputationType::GeneralPurpose => 1.2,
            vm_types::ComputationType::HighlyParallel => 0.8,
            vm_types::ComputationType::MemoryBound => 1.0,
        };

        // Add reconfiguration overhead for first-time execution
        let reconfiguration_cost = if self.reconfiguration_overhead > 0 {
            println!("Applying reconfiguration overhead: {} cycles", self.reconfiguration_overhead);
            self.reconfiguration_overhead
        } else {
            0
        };

        let simulated_cycles = (task.estimated_execution_time as f32 * execution_factor) as u64 + reconfiguration_cost;

        // Generate specialized result for reconfigurable computing
        let mut result = Vec::new();
        for i in 0..16 { // FPGAs can generate structured results
            result.push(((task.id * 30 + i as u64) % 256) as u8);
        }

        println!("CGRA/FPGA execution completed in {} cycles (including {} reconfiguration), result: {:?}",
                simulated_cycles, reconfiguration_cost, &result[..8]);
        Ok(result)
    }
}

impl ComputeTile for CgraFpgaTile {
    fn execute_task(&mut self, task: &Task) -> Result<Vec<u8>, String> {
        if !self.is_available {
            return Err("CGRA/FPGA tile is not available".to_string());
        }

        // Reconfigurable logic has reconfiguration overhead but high efficiency
        let task_load = (task.estimated_execution_time as f32 / 200.0).min(0.05); // Lower load impact due to efficiency
        self.update_load((self.current_load + task_load).min(1.0));

        let result = self.simulate_cgra_execution(task)?;

        // Reduce reconfiguration overhead after first execution (logic is now configured)
        if self.reconfiguration_overhead > 0 {
            // Reduce overhead for subsequent similar tasks
            self.reconfiguration_overhead = self.reconfiguration_overhead / 2;
        }

        // Reduce load after execution
        let new_load = (self.current_load - task_load).max(0.0);
        self.update_load(new_load);

        Ok(result)
    }

    fn get_characteristics(&self) -> &HardwareCharacteristics {
        &self.characteristics
    }

    fn get_tile_type(&self) -> HardwareTileType {
        HardwareTileType::CGRA_FPGA
    }

    fn is_available(&self) -> bool {
        self.is_available && self.current_load < 0.8 // FPGAs are sensitive to reconfiguration conflicts
    }

    fn get_current_load(&self) -> f32 {
        self.current_load
    }

    fn update_load(&mut self, new_load: f32) {
        self.current_load = new_load;
        self.characteristics.current_load = new_load;
    }
}
