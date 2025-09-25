use std::collections::HashMap;
use vm_types::{Task, TaskHash, CachedResult};

// Merkle DAG: vm.ExecutionEngine.DataflowRuntime.MemoizationEngine
// Defines the interface for the memoization engine that caches computation results.
pub trait MemoizationEngine {
    fn check_cache(&self, task_hash: TaskHash) -> Option<CachedResult>;
    fn store_result(&mut self, task_hash: TaskHash, result: CachedResult);
    fn compute_task_hash(&self, task: &Task) -> TaskHash;
    fn invalidate_cache(&mut self, task_hash: TaskHash);
    fn clear_cache(&mut self);
}

pub struct MemoizationEngineImpl {
    cache: HashMap<TaskHash, CachedResult>,
    max_cache_size: usize,
}

impl MemoizationEngineImpl {
    pub fn new(max_cache_size: usize) -> Self {
        Self {
            cache: HashMap::new(),
            max_cache_size,
        }
    }

    /// Evict least recently used entries when cache is full
    fn evict_if_needed(&mut self) {
        if self.cache.len() >= self.max_cache_size {
            // Simple LRU: remove the oldest entry (smallest timestamp)
            if let Some(oldest_key) = self.cache.iter()
                .min_by_key(|(_, result)| result.timestamp)
                .map(|(key, _)| *key) {
                self.cache.remove(&oldest_key);
                println!("Evicted cached result for task {}", oldest_key);
            }
        }
    }
}

impl MemoizationEngine for MemoizationEngineImpl {
    fn check_cache(&self, task_hash: TaskHash) -> Option<CachedResult> {
        self.cache.get(&task_hash).cloned()
    }

    fn store_result(&mut self, task_hash: TaskHash, result: CachedResult) {
        self.evict_if_needed();
        self.cache.insert(task_hash, result.clone());
        println!("Cached result for task {} (cache size: {})", task_hash, self.cache.len());
    }

    fn compute_task_hash(&self, task: &Task) -> TaskHash {
        use std::collections::hash_map::DefaultHasher;
        use std::hash::{Hash, Hasher};

        let mut hasher = DefaultHasher::new();

        // Hash the task ID
        task.id.hash(&mut hasher);

        // Hash the operation (instructions)
        for instruction in &task.operation {
            instruction.hash(&mut hasher);
        }

        // Hash dependencies (order matters)
        for &dep in &task.dependencies {
            dep.hash(&mut hasher);
        }

        hasher.finish()
    }

    fn invalidate_cache(&mut self, task_hash: TaskHash) {
        if self.cache.remove(&task_hash).is_some() {
            println!("Invalidated cache for task {}", task_hash);
        }
    }

    fn clear_cache(&mut self) {
        let size = self.cache.len();
        self.cache.clear();
        println!("Cleared entire cache (removed {} entries)", size);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vm_types::{Task, TaskCharacteristics, ComputationType, Instruction};

    fn create_test_task(id: u64, deps: Vec<u64>) -> Task {
        Task {
            id,
            operation: vec![Instruction::Halt],
            dependencies: deps,
            estimated_execution_time: 100,
            characteristics: TaskCharacteristics {
                computation_type: ComputationType::GeneralPurpose,
                data_size: 1024,
                parallelism_factor: 1,
                memory_intensity: 0.5,
            },
        }
    }

    #[test]
    fn test_engine_creation() {
        let engine = MemoizationEngineImpl::new(100);
        assert!(engine.check_cache(12345).is_none());
    }

    #[test]
    fn test_task_hash_consistency() {
        let engine = MemoizationEngineImpl::new(100);
        let task1 = create_test_task(42, vec![1, 2, 3]);
        let task2 = create_test_task(42, vec![1, 2, 3]);

        let hash1 = engine.compute_task_hash(&task1);
        let hash2 = engine.compute_task_hash(&task2);

        // Same tasks should have same hash
        assert_eq!(hash1, hash2);
    }

    #[test]
    fn test_task_hash_uniqueness() {
        let engine = MemoizationEngineImpl::new(100);
        let task1 = create_test_task(42, vec![1, 2, 3]);
        let task2 = create_test_task(43, vec![1, 2, 3]); // Different ID
        let task3 = create_test_task(42, vec![1, 2, 4]); // Different deps

        let hash1 = engine.compute_task_hash(&task1);
        let hash2 = engine.compute_task_hash(&task2);
        let hash3 = engine.compute_task_hash(&task3);

        // Different tasks should have different hashes
        assert_ne!(hash1, hash2);
        assert_ne!(hash1, hash3);
        assert_ne!(hash2, hash3);
    }

    #[test]
    fn test_cache_store_and_retrieve() {
        let mut engine = MemoizationEngineImpl::new(100);
        let task = create_test_task(42, vec![]);
        let task_hash = engine.compute_task_hash(&task);

        // Initially not in cache
        assert!(engine.check_cache(task_hash).is_none());

        // Store result
        let result_data = vec![1, 2, 3, 4, 5];
        engine.store_result(task_hash, CachedResult {
            task_hash,
            result_data: result_data.clone(),
            timestamp: 12345,
        });

        // Now should be in cache
        let cached = engine.check_cache(task_hash);
        assert!(cached.is_some());
        let cached_result = cached.unwrap();
        assert_eq!(cached_result.result_data, result_data);
        assert_eq!(cached_result.timestamp, 12345);
    }

    #[test]
    fn test_cache_invalidation() {
        let mut engine = MemoizationEngineImpl::new(100);
        let task = create_test_task(42, vec![]);
        let task_hash = engine.compute_task_hash(&task);

        // Store result
        engine.store_result(task_hash, CachedResult {
            task_hash,
            result_data: vec![1, 2, 3],
            timestamp: 12345,
        });

        // Verify it's cached
        assert!(engine.check_cache(task_hash).is_some());

        // Invalidate cache
        engine.invalidate_cache(task_hash);

        // Should no longer be in cache
        assert!(engine.check_cache(task_hash).is_none());
    }

    #[test]
    fn test_cache_capacity_limit() {
        let mut engine = MemoizationEngineImpl::new(2); // Only 2 entries allowed

        // Add first entry
        let task1 = create_test_task(1, vec![]);
        let hash1 = engine.compute_task_hash(&task1);
        engine.store_result(hash1, CachedResult {
            task_hash: hash1,
            result_data: vec![1],
            timestamp: 100,
        });

        // Add second entry
        let task2 = create_test_task(2, vec![]);
        let hash2 = engine.compute_task_hash(&task2);
        engine.store_result(hash2, CachedResult {
            task_hash: hash2,
            result_data: vec![2],
            timestamp: 200,
        });

        // Both should be in cache
        assert!(engine.check_cache(hash1).is_some());
        assert!(engine.check_cache(hash2).is_some());

        // Add third entry (should evict oldest - hash1 with timestamp 100)
        let task3 = create_test_task(3, vec![]);
        let hash3 = engine.compute_task_hash(&task3);
        engine.store_result(hash3, CachedResult {
            task_hash: hash3,
            result_data: vec![3],
            timestamp: 300,
        });

        // hash1 should be evicted, hash2 and hash3 should remain
        assert!(engine.check_cache(hash1).is_none());
        assert!(engine.check_cache(hash2).is_some());
        assert!(engine.check_cache(hash3).is_some());
    }

    #[test]
    fn test_cache_clear() {
        let mut engine = MemoizationEngineImpl::new(100);

        // Add multiple entries
        for i in 0..5 {
            let task = create_test_task(i, vec![]);
            let hash = engine.compute_task_hash(&task);
            engine.store_result(hash, CachedResult {
                task_hash: hash,
                result_data: vec![i as u8],
                timestamp: i as u64,
            });
        }

        // All should be in cache
        for i in 0..5 {
            let task = create_test_task(i, vec![]);
            let hash = engine.compute_task_hash(&task);
            assert!(engine.check_cache(hash).is_some());
        }

        // Clear cache
        engine.clear_cache();

        // All should be gone
        for i in 0..5 {
            let task = create_test_task(i, vec![]);
            let hash = engine.compute_task_hash(&task);
            assert!(engine.check_cache(hash).is_none());
        }
    }
}
