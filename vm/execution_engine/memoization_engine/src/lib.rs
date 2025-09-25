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
