use vm_types::{Task, HardwareCharacteristics, HardwareTileType};

// Merkle DAG: vm.VirtualHardware
// A common trait for any computational tile.
pub trait ComputeTile {
    /// Execute a computational task on this tile.
    fn execute_task(&mut self, task: &Task) -> Result<Vec<u8>, String>;

    /// Get the current hardware characteristics of this tile.
    fn get_characteristics(&self) -> &HardwareCharacteristics;

    /// Get the tile type.
    fn get_tile_type(&self) -> HardwareTileType;

    /// Check if the tile is available for task execution.
    fn is_available(&self) -> bool;

    /// Get current load (0.0 = idle, 1.0 = fully loaded).
    fn get_current_load(&self) -> f32;

    /// Update the tile's load after task execution.
    fn update_load(&mut self, new_load: f32);
}
