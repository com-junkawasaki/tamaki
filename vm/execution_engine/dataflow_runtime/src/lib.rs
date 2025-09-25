use std::collections::{HashMap, VecDeque};
use vm_types::{Dag, TaskId};

// Merkle DAG: vm.ExecutionEngine.DataflowRuntime
// Defines the interface for the dataflow runtime, which manages DAG-based execution.
pub trait DataflowRuntime {
    fn schedule_dag(&self, dag: &Dag) -> Result<Vec<TaskId>, String>;
}

pub struct DataflowRuntimeImpl;

impl DataflowRuntimeImpl {
    pub fn new() -> Self {
        Self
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

        println!("Execution order: {:?}", execution_order);
        Ok(execution_order)
    }
}
