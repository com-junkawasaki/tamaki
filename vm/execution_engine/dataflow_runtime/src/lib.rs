use std::collections::{HashMap, VecDeque};
use vm_types::{Dag, TaskId, CachedResult, Task};
use memoization_engine::{MemoizationEngine, MemoizationEngineImpl};

// Merkle DAG: vm.ExecutionEngine.DataflowRuntime
// Defines the interface for the dataflow runtime, which manages DAG-based execution.
pub trait DataflowRuntime {
    fn schedule_dag(&self, dag: &Dag) -> Result<Vec<TaskId>, String>;
    fn schedule_with_critical_path(&self, dag: &Dag) -> Result<Vec<TaskId>, String>;
    fn cache_task_result(&mut self, task: &Task, result_data: Vec<u8>);
}

pub struct DataflowRuntimeImpl {
    memoization_engine: MemoizationEngineImpl,
}

impl DataflowRuntimeImpl {
    pub fn new() -> Self {
        Self {
            memoization_engine: MemoizationEngineImpl::new(100), // Cache up to 100 results
        }
    }

    /// Performs topological sort on the DAG to determine execution order.
    /// Returns a vector of task IDs in execution order, or an error if the DAG has cycles.
    fn topological_sort(&self, dag: &Dag) -> Result<Vec<TaskId>, String> {
        let mut in_degree: HashMap<TaskId, usize> = HashMap::new();
        let mut adj_list: HashMap<TaskId, Vec<TaskId>> = HashMap::new();

        // Initialize in-degrees and adjacency list
        for task in &dag.tasks {
            in_degree.insert(task.id, 0);
            adj_list.insert(task.id, Vec::new());
        }

        // Build the graph
        for task in &dag.tasks {
            for &dep in &task.dependencies {
                adj_list.get_mut(&dep).unwrap().push(task.id);
                *in_degree.get_mut(&task.id).unwrap() += 1;
            }
        }

        // Find nodes with no incoming edges (in-degree 0)
        let mut queue: VecDeque<TaskId> = in_degree.iter()
            .filter(|&(_, &deg)| deg == 0)
            .map(|(&id, _)| id)
            .collect();

        let mut result = Vec::new();

        while let Some(task_id) = queue.pop_front() {
            result.push(task_id);

            // Reduce in-degree of neighbors
            if let Some(neighbors) = adj_list.get(&task_id) {
                for &neighbor in neighbors {
                    if let Some(deg) = in_degree.get_mut(&neighbor) {
                        *deg -= 1;
                        if *deg == 0 {
                            queue.push_back(neighbor);
                        }
                    }
                }
            }
        }

        // Check for cycles
        if result.len() != dag.tasks.len() {
            return Err("DAG contains cycles".to_string());
        }

        Ok(result)
    }
}

impl DataflowRuntime for DataflowRuntimeImpl {
    fn schedule_dag(&self, dag: &Dag) -> Result<Vec<TaskId>, String> {
        println!("Scheduling DAG with {} tasks", dag.tasks.len());

        // Perform topological sort to get execution order
        let execution_order = self.topological_sort(dag)?;

        // Check memoization cache and filter out cached tasks
        let mut tasks_to_execute = Vec::new();
        let mut cached_tasks = Vec::new();

        for &task_id in &execution_order {
            let task = dag.tasks.iter().find(|t| t.id == task_id).unwrap();
            let task_hash = self.memoization_engine.compute_task_hash(task);

            if let Some(cached_result) = self.memoization_engine.check_cache(task_hash) {
                println!("Task {} found in cache (hash: {})", task_id, task_hash);
                cached_tasks.push((task_id, cached_result));
            } else {
                tasks_to_execute.push(task_id);
            }
        }

        println!("Tasks to execute: {:?} ({} total, {} cached)",
                 tasks_to_execute, execution_order.len(), cached_tasks.len());
        println!("Cached tasks: {:?}", cached_tasks.iter().map(|(id, _)| id).collect::<Vec<_>>());

        Ok(tasks_to_execute)
    }

    fn schedule_with_critical_path(&self, dag: &Dag) -> Result<Vec<TaskId>, String> {
        println!("Scheduling DAG with critical path consideration ({} tasks)", dag.tasks.len());

        // Perform topological sort first
        let topo_order = self.topological_sort(dag)?;

        // Calculate earliest start/finish times (forward pass)
        let (est, eft) = self.calculate_earliest_times(dag, &topo_order)?;

        // Calculate latest start/finish times (backward pass)
        let (lst, lft) = self.calculate_latest_times(dag, &topo_order, &eft)?;

        // Find critical path tasks (slack = 0)
        let critical_tasks = self.find_critical_path_tasks(dag, &est, &lst)?;

        // Prioritize critical path tasks and schedule others
        let prioritized_order = self.prioritize_tasks(dag, &critical_tasks, &topo_order)?;

        // Check memoization cache and filter out cached tasks from the prioritized order
        let mut tasks_to_execute = Vec::new();
        let mut cached_tasks = Vec::new();

        for &task_id in &prioritized_order {
            let task = dag.tasks.iter().find(|t| t.id == task_id).unwrap();
            let task_hash = self.memoization_engine.compute_task_hash(task);

            if let Some(cached_result) = self.memoization_engine.check_cache(task_hash) {
                println!("Critical path task {} found in cache (hash: {})", task_id, task_hash);
                cached_tasks.push((task_id, cached_result));
            } else {
                tasks_to_execute.push(task_id);
            }
        }

        println!("Critical path tasks: {:?}", critical_tasks);
        println!("Prioritized execution order: {:?}", prioritized_order);
        println!("Tasks to execute after memoization: {:?} ({} total, {} cached)",
                 tasks_to_execute, prioritized_order.len(), cached_tasks.len());

        Ok(tasks_to_execute)
    }

    fn cache_task_result(&mut self, task: &Task, result_data: Vec<u8>) {
        let task_hash = self.memoization_engine.compute_task_hash(task);
        let cached_result = CachedResult {
            task_hash,
            result_data,
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
        };
        self.memoization_engine.store_result(task_hash, cached_result);
    }
}

impl DataflowRuntimeImpl {
    /// Calculate earliest start time (EST) and earliest finish time (EFT) for all tasks
    fn calculate_earliest_times(&self, dag: &Dag, topo_order: &[TaskId]) -> Result<(HashMap<TaskId, u64>, HashMap<TaskId, u64>), String> {
        let mut est: HashMap<TaskId, u64> = HashMap::new();
        let mut eft: HashMap<TaskId, u64> = HashMap::new();

        // Initialize EST for tasks with no dependencies
        for task in &dag.tasks {
            if task.dependencies.is_empty() {
                est.insert(task.id, 0);
                eft.insert(task.id, task.estimated_execution_time);
            }
        }

        // Process tasks in topological order
        for &task_id in topo_order {
            let task = dag.tasks.iter().find(|t| t.id == task_id).unwrap();

            // EST = max(EFT of all predecessors)
            let mut max_pred_eft = 0;
            for &pred_id in &task.dependencies {
                if let Some(pred_eft) = eft.get(&pred_id) {
                    max_pred_eft = max_pred_eft.max(*pred_eft);
                }
            }

            est.insert(task_id, max_pred_eft);
            eft.insert(task_id, max_pred_eft + task.estimated_execution_time);
        }

        Ok((est, eft))
    }

    /// Calculate latest start time (LST) and latest finish time (LFT) for all tasks
    fn calculate_latest_times(&self, dag: &Dag, topo_order: &[TaskId], eft: &HashMap<TaskId, u64>) -> Result<(HashMap<TaskId, u64>, HashMap<TaskId, u64>), String> {
        let mut lst: HashMap<TaskId, u64> = HashMap::new();
        let mut lft: HashMap<TaskId, u64> = HashMap::new();

        // Find the maximum EFT (makespan) as the LFT for tasks with no successors
        let makespan = eft.values().max().unwrap_or(&0);

        // Initialize LFT for tasks with no successors
        for task in &dag.tasks {
            let has_successors = dag.tasks.iter().any(|t| t.dependencies.contains(&task.id));
            if !has_successors {
                lft.insert(task.id, *makespan);
                lst.insert(task.id, makespan.saturating_sub(task.estimated_execution_time));
            }
        }

        // Process tasks in reverse topological order
        for &task_id in topo_order.iter().rev() {
            let task = dag.tasks.iter().find(|t| t.id == task_id).unwrap();

            // LFT = min(LST of all successors)
            let mut min_succ_lst = *makespan;
            for successor in &dag.tasks {
                if successor.dependencies.contains(&task_id) {
                    if let Some(succ_lst) = lst.get(&successor.id) {
                        min_succ_lst = min_succ_lst.min(*succ_lst);
                    }
                }
            }

            lft.insert(task_id, min_succ_lst);
            lst.insert(task_id, min_succ_lst.saturating_sub(task.estimated_execution_time));
        }

        Ok((lst, lft))
    }

    /// Find tasks that are on the critical path (slack = 0)
    fn find_critical_path_tasks(&self, dag: &Dag, est: &HashMap<TaskId, u64>, lst: &HashMap<TaskId, u64>) -> Result<Vec<TaskId>, String> {
        let mut critical_tasks = Vec::new();

        for task in &dag.tasks {
            let task_est = est.get(&task.id).unwrap_or(&0);
            let task_lst = lst.get(&task.id).unwrap_or(&0);

            // Slack = LST - EST
            if task_lst.saturating_sub(*task_est) == 0 {
                critical_tasks.push(task.id);
            }
        }

        Ok(critical_tasks)
    }

    /// Prioritize tasks based on critical path and topological order
    fn prioritize_tasks(&self, dag: &Dag, critical_tasks: &[TaskId], topo_order: &[TaskId]) -> Result<Vec<TaskId>, String> {
        let mut prioritized = Vec::new();
        let mut remaining: Vec<TaskId> = topo_order.to_vec();

        // First, schedule critical path tasks in topological order
        for &task_id in topo_order {
            if critical_tasks.contains(&task_id) {
                prioritized.push(task_id);
                if let Some(pos) = remaining.iter().position(|&x| x == task_id) {
                    remaining.remove(pos);
                }
            }
        }

        // Then add remaining tasks
        prioritized.extend(remaining);

        Ok(prioritized)
    }
}
