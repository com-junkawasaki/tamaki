//! # VM Types
//!
//! This crate defines the core data types that are shared across the entire
//! Autopoietic VM ecosystem. These types form the fundamental vocabulary for
//! actors, messages, and the laws of the digital universe.

use aes_gcm::{Aes256Gcm, Key, Nonce, KeyInit};
use aes_gcm::aead::Aead;
use rand::RngCore;
use serde::{Deserialize, Serialize};
use std::convert::TryInto;
use std::collections::HashMap;

/// Represents a single instruction for the VonNeumannCore.
/// For simplicity, we'll define a simple RISC-like instruction set.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Instruction {
    /// Load value from memory address into register.
    Load { dest_reg: u8, addr: u64 },
    /// Store value from register to memory address.
    Store { src_reg: u8, addr: u64 },
    /// Add two source registers into a destination register.
    Add { dest_reg: u8, src1_reg: u8, src2_reg: u8 },
    /// Subtract second source register from first into a destination register.
    Sub { dest_reg: u8, src1_reg: u8, src2_reg: u8 },
    /// Jump to a new instruction pointer if register is zero.
    Jz { reg: u8, new_ip: u64 },
    /// Halt execution.
    Halt,
}

/// Types of computation that tasks can perform.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ComputationType {
    GeneralPurpose,     // General CPU workloads
    HighlyParallel,     // GPU-like parallel processing
    Reconfigurable,     // FPGA/CGRA adaptable logic
    MemoryBound,        // PIM memory-intensive operations
}

/// Characteristics of a computational task for hardware selection.
#[derive(Debug, Clone)]
pub struct TaskCharacteristics {
    pub computation_type: ComputationType,
    pub data_size: usize,           // Size of data to process in bytes
    pub parallelism_factor: u32,    // Degree of parallelism (1 = sequential, >1 = parallel)
    pub memory_intensity: f32,      // 0.0 = compute-bound, 1.0 = memory-bound
}

// --- Foundational Identifiers ---

/// A unique, content-addressable identifier for any actor in the VM.
///
/// This is typically the Blake3 hash of the actor's genesis source chain entry,
/// ensuring that every actor has a deterministic and verifiable ID from its birth.
/// It is represented as a Base58-encoded string for readability.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ActorId(pub String);

impl std::fmt::Display for ActorId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl ActorId {
    /// Generates a new unique ActorId based on random data
    pub fn generate() -> Self {
        use rand::Rng;
        let mut rng = rand::thread_rng();
        let random_bytes: [u8; 32] = rng.gen();
        let hash = blake3::hash(&random_bytes);
        Self(bs58::encode(hash.as_bytes()).into_string())
    }
}

/// A content-addressable identifier for a specific entry in an actor's source chain.
///
/// Calculated as `blake3(previous_entry_hash + current_entry_data)`.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct EntryId(pub String);

/// An encryption key used by an actor to protect its private data.
///
/// Each actor has its own unique encryption key, derived from its genesis
/// entry. This ensures that only the actor itself can decrypt its private data.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ActorEncryptionKey(pub [u8; 32]);

impl ActorEncryptionKey {
    /// Generates a new random encryption key.
    pub fn generate() -> Self {
        let mut key = [0u8; 32];
        rand::thread_rng().fill_bytes(&mut key);
        ActorEncryptionKey(key)
    }

    /// Derives an encryption key from an actor's ID.
    ///
    /// This creates a deterministic key from the actor ID, ensuring
    /// that the same actor always uses the same key.
    pub fn from_actor_id(actor_id: &ActorId) -> Self {
        let hash = blake3::hash(actor_id.0.as_bytes());
        let key_bytes: [u8; 32] = hash.as_bytes()[..32].try_into().unwrap();
        ActorEncryptionKey(key_bytes)
    }

    /// Encrypts data using this key.
    pub fn encrypt(&self, data: &[u8]) -> Result<EncryptedData, String> {
        let key = Key::<Aes256Gcm>::from_slice(&self.0);
        let cipher = Aes256Gcm::new(key);
        let mut nonce_bytes = [0u8; 12];
        rand::thread_rng().fill_bytes(&mut nonce_bytes);
        let nonce = Nonce::from_slice(&nonce_bytes);

        let ciphertext = cipher.encrypt(nonce, data)
            .map_err(|e| format!("Encryption failed: {:?}", e))?;

        Ok(EncryptedData {
            nonce: nonce_bytes,
            ciphertext,
        })
    }

    /// Decrypts data using this key.
    pub fn decrypt(&self, encrypted_data: &EncryptedData) -> Result<Vec<u8>, String> {
        let key = Key::<Aes256Gcm>::from_slice(&self.0);
        let cipher = Aes256Gcm::new(key);
        let nonce = Nonce::from_slice(&encrypted_data.nonce);

        cipher.decrypt(nonce, encrypted_data.ciphertext.as_slice())
            .map_err(|e| format!("Decryption failed: {:?}", e))
    }
}

/// Encrypted data that can only be decrypted by the actor that owns the key.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EncryptedData {
    pub nonce: [u8; 12],
    pub ciphertext: Vec<u8>,
}


// --- Core Architectural Concepts ---

/// A unique identifier for a task in the dataflow graph.
pub type TaskId = u64;

/// Represents a single task in a Directed Acyclic Graph (DAG).
#[derive(Debug, Clone)]
pub struct Task {
    pub id: TaskId,
    /// The actual operation to be performed. This could be a sequence of instructions
    /// or a more abstract operation.
    pub operation: Vec<Instruction>,
    /// A list of `TaskId`s that must be completed before this task can start.
    pub dependencies: Vec<TaskId>,
    /// Estimated execution time in arbitrary time units.
    /// This is used for critical path analysis and scheduling.
    pub estimated_execution_time: u64,
    /// Characteristics of this task for hardware selection.
    pub characteristics: TaskCharacteristics,
    /// The Well-becoming score of the task, used for prioritizing tasks with higher scores.
    pub well_becoming_score: Option<WellBecomingScore>,
    /// The amount of gen required to execute this task.
    pub required_gen: Gen,
}

/// Represents a full Directed Acyclic Graph of tasks.
#[derive(Debug, Clone)]
pub struct Dag {
    pub tasks: Vec<Task>,
}

impl Dag {
    /// Get all task IDs in the DAG
    pub fn get_all_task_ids(&self) -> Vec<TaskId> {
        self.tasks.iter().map(|task| task.id).collect()
    }

    /// Get a task by its ID
    pub fn get_task(&self, task_id: TaskId) -> Option<&Task> {
        self.tasks.iter().find(|task| task.id == task_id)
    }

    /// Get a mutable reference to a task by its ID
    pub fn get_task_mut(&mut self, task_id: TaskId) -> Option<&mut Task> {
        self.tasks.iter_mut().find(|task| task.id == task_id)
    }
}

/// Represents the amount of generative potential a process possesses or consumes.
///
/// `Gen` is the fundamental unit of energy and generative potential, the lifeblood of the cosmos.
/// It is governed by the Meta-DNA's Law of Conservation. It is a discrete quantity.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, Default)]
pub struct Gen(pub u128);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, Default)]
pub struct Energy(pub u64);

/// Represents a fragment of an actor's mutable, genetic code.
///
/// The Actor-DNA is composed of these fragments, which define the actor's
/// unique behaviors and strategies. They can be code, configuration strings,
/// or any other data that the actor's runtime can interpret.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct DnaFragment(pub String);


// --- Well-becoming Principle Types ---

/// A composite score representing a process's contribution to the "Well-becoming" of the whole.
///
/// This score is calculated by the `ImmuneActor` (The Harmonizer) based on various metrics
/// and is central to the evolutionary pressures within the VM. It represents a dynamic process,
/// not a static state.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd, Serialize, Deserialize, Default)]
pub struct WellBecomingScore(pub f64);

/// Defines the lifecycle stages of any `gen-process` within the VM.
///
/// This represents a cyclical, not linear, path: a process contributes and then
/// gracefully transforms (Apomorphosis) to return its `gen` to the cosmic whole,

/// allowing for new becoming.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum LifecycleStatus {
    /// Process is being created, allocating initial gen.
    Generation,
    /// Process is initializing, not yet contributing.
    Maturation,
    /// Process is actively performing its role.
    Contribution,
    /// Process is gracefully decomposing and releasing gen.
    Apomorphosis,
    /// The final state before resources are recycled.
    Decomposition,
}


// --- Actor State and Communication ---

/// An entry in an actor's personal, immutable history ledger.
///
/// The source chain is the actor's source of truth, defining its identity
/// and state. Replaying these entries reconstructs the actor's current state.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourceChainEntry {
    pub entry_id: EntryId,
    pub previous_entry_id: Option<EntryId>,
    pub timestamp_ns: VmTime, // Unix timestamp in nanoseconds
    pub payload: EntryPayload,
}

/// The specific content of a `SourceChainEntry`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum EntryPayload {
    /// An event that represents a change to the actor's internal state.
    StateChangeEvent(StateChange),
    /// A record of a message sent to another actor.
    MessageSent(Message),
    /// A record of a message received from another actor.
    MessageReceived(Message),
}

// --- Time and Lifespan ---

/// Represents a point in time or a duration within the VM universe, measured in "ticks".
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, Default)]
pub struct VmTime(pub u128);

/// The number of nanoseconds in one standard "day" within the VM.
pub const NANOS_PER_DAY: u128 = 24 * 60 * 60 * 1_000_000_000;

/// The base lifespan of an actor, set to 1205 days.
pub const BASE_LIFESPAN_IN_DAYS: u128 = 1205;

/// The base lifespan of an actor, converted to nanoseconds.
pub const BASE_LIFESPAN_IN_NANOS: u128 = BASE_LIFESPAN_IN_DAYS * NANOS_PER_DAY;

impl VmTime {
    /// Get the current time in nanoseconds since Unix epoch.
    pub fn now() -> Self {
        Self(
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        )
    }
}

/// A message passed between actors.
///
/// Messages are the sole means of communication in the VM. They are immutable
/// and recorded on the source chains of both the sender and the receiver.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Message {
    pub from: ActorId,
    pub to: ActorId,
    pub body: MessageBody,
}

/// The content or "intent" of a message.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum MessageBody {
    /// A generic request to perform an action.
    Request {
        action: String,
        params: Vec<u8>,
    },
    /// A response to a previous request.
    Response {
        result: Result<Vec<u8>, String>,
    },
    /// A broadcast of information to any interested listeners.
    Gossip(GossipPayload),
    /// A request for another actor's Actor-DNA for potential crossover/learning.
    DnaExchangeRequest,
    /// A response containing a fragment of the actor's DNA.
    DnaExchangeResponse(Vec<DnaFragment>),
}

/// Represents the payload of a gossip message for sharing information across the actor network.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct GossipPayload {
    /// The ID of the actor that originated the gossip.
    pub originator: ActorId,
    /// A summary of the originator's Program Interaction Hypergraph.
    pub pih_summary: String,
    /// The originator's current WellBecomingScore.
    pub well_becoming_score: WellBecomingScore,
    /// Time-to-live for the gossip message to prevent infinite propagation.
    pub ttl: u8,
}

/// Represents a modification of an actor's internal state.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StateChange {
    pub description: String,
    // Using serde_json::Value for flexibility, allowing for structured state.
    pub state_diff: serde_json::Value,
}

// --- Program Interaction Hypergraph (PIH) - Actor's Internal Graph Structure ---

/// Represents the kind of a node in the cognitive graph.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum CognitiveNodeKind {
    /// Value node: SSA value, constant, argument, or return value.
    Val,
    /// Object node: Object, array, or composite data structure.
    Obj,
    /// State node: Memory state or versioned data.
    State,
    /// Control node: Control point, branch, or join point.
    Ctrl,
    /// UI node: User interface element or interaction point.
    UI,
    /// Concept node: Abstract concepts, memories, goals.
    Concept,
    /// Action node: Action primitives that can be executed.
    Action,
    /// Percept node: Sensory input, messages from other actors.
    Percept,
    /// Other node: Custom or specialized node types.
    Other,
}

/// Represents the kind of an edge in the cognitive graph.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum CognitiveEdgeKind {
    /// Event edge: Computation operations (add, mul, for, etc.)
    Event,
    /// Flow edge: Data or state flow relationships (effects, dependencies)
    Flow,
    /// Association edge: Conceptual relationships (implies, relates_to, causes)
    Association,
    /// Meta edge: Metadata relationships (alias, reference, etc.)
    Meta,
}

/// Represents the role of a node in an incidence relationship.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum CognitiveRoleKind {
    // Event roles
    DataIn,
    DataOut,
    CtrlIn,
    CtrlOut,
    StateIn,
    StateOut,
    Obj,
    ExcOut,
    // Flow roles
    Src,
    Dst,
    // Association roles
    Subject,
    Predicate,
    Object,
    // Meta roles
    Left,
    Right,
    // Custom roles (for extensibility)
    Custom(String),
}

/// A node in the actor's cognitive graph.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CognitiveNode {
    pub id: String,
    pub kind: CognitiveNodeKind,
    #[serde(rename = "type")]
    pub node_type: String,
    // Legacy field for backward compatibility (deprecated, use node_type instead)
    #[serde(rename = "entity_type", default)]
    pub entity_type: Option<String>,
    // Additional attributes based on kind
    #[serde(flatten)]
    pub attributes: HashMap<String, serde_json::Value>,
    /// Content ID for canonical representation (for content-addressable storage)
    #[serde(default = "default_cid")]
    pub cid: Option<String>,
    /// Node embedding vector computed by GNN
    #[serde(default)]
    pub embedding: Vec<f32>,
}

/// An edge in the actor's cognitive graph.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CognitiveEdge {
    pub id: String,
    pub kind: CognitiveEdgeKind,
    // Common attributes
    #[serde(default)]
    pub label: Option<String>,
    // Event-specific attributes (only used when kind is Event)
    #[serde(default)]
    pub opcode: Option<String>,
    #[serde(default)]
    pub dtype: Option<String>,
    #[serde(default = "default_can_throw")]
    pub can_throw: bool,
    #[serde(flatten)]
    pub attributes: HashMap<String, serde_json::Value>,
    /// Content ID for canonical representation (for content-addressable storage)
    #[serde(default = "default_cid")]
    pub cid: Option<String>,
}

/// An incidence connecting an edge to a node in the cognitive graph.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CognitiveIncidence {
    pub edge: String,
    pub node: String,
    pub role: CognitiveRoleKind,
    /// Index for ordering multiple incidences with same edge and role
    #[serde(default)]
    pub idx: Option<u32>,
    /// Additional attributes for this incidence
    #[serde(default)]
    pub attrs: HashMap<String, serde_json::Value>,
    /// Content ID for canonical representation (for content-addressable storage)
    #[serde(default = "default_cid")]
    pub cid: Option<String>,
}

/// The main cognitive graph structure - an actor's internal representation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CognitiveGraph {
    /// Metadata about the graph
    #[serde(default)]
    pub meta: HashMap<String, serde_json::Value>,
    /// All nodes in the cognitive graph
    pub nodes: Vec<CognitiveNode>,
    /// All edges in the cognitive graph
    pub edges: Vec<CognitiveEdge>,
    /// All incidences connecting nodes and edges
    pub incidences: Vec<CognitiveIncidence>,
    /// Node embeddings computed by GNN for learning-based optimization
    #[serde(default)]
    pub node_embeddings: HashMap<String, Vec<f32>>,
    /// Edge embeddings computed by GNN
    #[serde(default)]
    pub edge_embeddings: HashMap<String, Vec<f32>>,
    /// Content ID for the entire cognitive graph
    #[serde(default = "default_cid")]
    pub graph_cid: Option<String>,
}

/// Default function for CID field (returns None)
fn default_cid() -> Option<String> {
    None
}

/// Default function for can_throw field (returns false)
fn default_can_throw() -> bool {
    false
}

impl CognitiveGraph {
    /// Create a new empty cognitive graph.
    pub fn new() -> Self {
        Self {
            meta: HashMap::new(),
            nodes: Vec::new(),
            edges: Vec::new(),
            incidences: Vec::new(),
            node_embeddings: HashMap::new(),
            edge_embeddings: HashMap::new(),
            graph_cid: None,
        }
    }

    /// Add a new node to the cognitive graph.
    pub fn add_node(&mut self, node: CognitiveNode) {
        self.nodes.push(node);
    }

    /// Add a new edge to the cognitive graph.
    pub fn add_edge(&mut self, edge: CognitiveEdge) {
        self.edges.push(edge);
    }

    /// Add a new incidence to the cognitive graph.
    pub fn add_incidence(&mut self, incidence: CognitiveIncidence) {
        self.incidences.push(incidence);
    }

    /// Find a node by ID.
    pub fn get_node(&self, node_id: &str) -> Option<&CognitiveNode> {
        self.nodes.iter().find(|n| n.id == node_id)
    }

    /// Find an edge by ID.
    pub fn get_edge(&self, edge_id: &str) -> Option<&CognitiveEdge> {
        self.edges.iter().find(|e| e.id == edge_id)
    }

    /// Get all nodes connected to a given edge.
    pub fn get_edge_nodes(&self, edge_id: &str) -> Vec<&CognitiveNode> {
        let connected_node_ids: Vec<&String> = self.incidences
            .iter()
            .filter(|inc| inc.edge == edge_id)
            .map(|inc| &inc.node)
            .collect();

        self.nodes
            .iter()
            .filter(|node| connected_node_ids.contains(&&node.id))
            .collect()
    }
}

// --- Graph Neural Network (GNN) - Actor's Thinking Engine ---

/// Features extracted from the CognitiveGraph for GNN processing.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GnnFeatures {
    pub node_features: HashMap<String, Vec<f32>>,
    pub edge_features: HashMap<String, Vec<f32>>,
    pub global_features: Vec<f32>,
    pub adjacency_matrix: Vec<Vec<f32>>, // Node-to-node connections
    pub edge_index: Vec<Vec<String>>,    // Edge connectivity [2, num_edges] - use String IDs
}

/// A simple GNN implementation for cognitive graph processing.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GnnCore {
    pub input_dim: usize,
    pub hidden_dim: usize,
    pub output_dim: usize,
    pub num_layers: usize,
    pub dropout: f32,
    /// Learned parameters (weights) for the GNN
    pub node_weights: Vec<Vec<Vec<f32>>>,
    pub edge_weights: Vec<Vec<Vec<f32>>>,
}

impl GnnCore {
    /// Create a new GNN core.
    pub fn new(input_dim: usize, hidden_dim: usize, output_dim: usize, num_layers: usize, dropout: f32) -> Self {
        let mut node_weights = Vec::new();
        let mut edge_weights = Vec::new();

        // Initialize weights (simplified random initialization)
        for layer in 0..num_layers {
            let in_dim = if layer == 0 { input_dim } else { hidden_dim };
            let out_dim = if layer == num_layers - 1 { output_dim } else { hidden_dim };

            let mut layer_node_weights = Vec::new();
            let mut layer_edge_weights = Vec::new();

            for _ in 0..out_dim {
                layer_node_weights.push(vec![0.1; in_dim]); // Simplified initialization
                layer_edge_weights.push(vec![0.1; in_dim * 2]); // For message passing
            }

            node_weights.push(layer_node_weights);
            edge_weights.push(layer_edge_weights);
        }

        Self {
            input_dim,
            hidden_dim,
            output_dim,
            num_layers,
            dropout,
            node_weights,
            edge_weights,
        }
    }

    /// Forward pass through the GNN.
    pub fn forward(&self, graph: &CognitiveGraph, features: &GnnFeatures) -> (HashMap<String, Vec<f32>>, HashMap<String, Vec<f32>>) {
        let mut node_embeddings = features.node_features.clone();
        let mut edge_embeddings = features.edge_features.clone();

        // Simplified message passing for multiple layers
        for layer in 0..self.num_layers {
            let (new_node_emb, new_edge_emb) = self.message_passing_layer(
                &node_embeddings,
                &edge_embeddings,
                features,
                layer
            );

            node_embeddings = new_node_emb;
            edge_embeddings = new_edge_emb;
        }

        (node_embeddings, edge_embeddings)
    }

    /// Single layer of message passing.
    fn message_passing_layer(
        &self,
        node_embeddings: &HashMap<String, Vec<f32>>,
        edge_embeddings: &HashMap<String, Vec<f32>>,
        features: &GnnFeatures,
        layer: usize,
    ) -> (HashMap<String, Vec<f32>>, HashMap<String, Vec<f32>>) {
        let mut new_node_embeddings = HashMap::new();
        let mut new_edge_embeddings = HashMap::new();

        // Update node embeddings
        for (node_id, node_feat) in node_embeddings {
            let messages = self.aggregate_messages(node_id, node_embeddings, edge_embeddings, features);
            let updated_embedding = self.update_node(node_feat, &messages, layer);
            new_node_embeddings.insert(node_id.clone(), updated_embedding);
        }

        // Update edge embeddings
        for (edge_id, edge_feat) in edge_embeddings {
            let updated_embedding = self.update_edge(edge_id, edge_feat, &new_node_embeddings, layer);
            new_edge_embeddings.insert(edge_id.clone(), updated_embedding);
        }

        (new_node_embeddings, new_edge_embeddings)
    }

    /// Aggregate messages from neighboring nodes.
    fn aggregate_messages(
        &self,
        node_id: &str,
        node_embeddings: &HashMap<String, Vec<f32>>,
        edge_embeddings: &HashMap<String, Vec<f32>>,
        features: &GnnFeatures,
    ) -> Vec<f32> {
        // Find connected edges and aggregate their embeddings
        let connected_edges: Vec<&String> = features.edge_index.iter()
            .flatten()
            .filter(|edge_id| {
                // Check if this edge connects to our node
                // Simplified: just return empty for now
                false
            })
            .collect();

        // For now, return zero vector (placeholder implementation)
        vec![0.0; self.hidden_dim]
    }

    /// Update a node's embedding based on aggregated messages.
    fn update_node(&self, node_embedding: &[f32], messages: &[f32], layer: usize) -> Vec<f32> {
        // Simplified linear transformation
        let weights = &self.node_weights[layer];

        let mut new_embedding = vec![0.0; self.output_dim];

        for (i, weight_row) in weights.iter().enumerate() {
            for (j, &w) in weight_row.iter().enumerate() {
                if j < node_embedding.len() {
                    new_embedding[i] += node_embedding[j] * w;
                }
                if j < messages.len() {
                    new_embedding[i] += messages[j] * w;
                }
            }
        }

        new_embedding
    }

    /// Update an edge's embedding.
    fn update_edge(&self, edge_id: &str, edge_embedding: &[f32], node_embeddings: &HashMap<String, Vec<f32>>, layer: usize) -> Vec<f32> {
        // Simplified update - just return the same embedding for now
        edge_embedding.to_vec()
    }
}

impl Default for GnnCore {
    fn default() -> Self {
        Self::new(64, 128, 64, 3, 0.1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_task_creation() {
        let task = Task {
            id: 42,
            operation: vec![Instruction::Halt],
            dependencies: vec![1, 2, 3],
            estimated_execution_time: 100,
            characteristics: TaskCharacteristics {
                computation_type: ComputationType::GeneralPurpose,
                data_size: 1024,
                parallelism_factor: 1,
                memory_intensity: 0.5,
            },
            well_becoming_score: Some(WellBecomingScore(0.8)),
            required_gen: Gen(100),
        };

        assert_eq!(task.id, 42);
        assert_eq!(task.operation.len(), 1);
        assert_eq!(task.dependencies, vec![1, 2, 3]);
        assert_eq!(task.estimated_execution_time, 100);
        assert_eq!(task.characteristics.computation_type, ComputationType::GeneralPurpose);
        assert_eq!(task.well_becoming_score, Some(WellBecomingScore(0.8)));
        assert_eq!(task.required_gen, Gen(100));
    }

    #[test]
    fn test_dag_creation() {
        let task = Task {
            id: 1,
            operation: vec![Instruction::Halt],
            dependencies: vec![],
            estimated_execution_time: 50,
            characteristics: TaskCharacteristics {
                computation_type: ComputationType::GeneralPurpose,
                data_size: 512,
                parallelism_factor: 1,
                memory_intensity: 0.3,
            },
            well_becoming_score: Some(WellBecomingScore(0.6)),
            required_gen: Gen(50),
        };

        let dag = Dag { tasks: vec![task] };
        assert_eq!(dag.tasks.len(), 1);
        assert_eq!(dag.tasks[0].id, 1);
    }

    #[test]
    fn test_dag_methods() {
        let mut dag = Dag { tasks: vec![] };

        let task1 = Task {
            id: 1,
            operation: vec![Instruction::Halt],
            dependencies: vec![],
            estimated_execution_time: 50,
            characteristics: TaskCharacteristics {
                computation_type: ComputationType::GeneralPurpose,
                data_size: 512,
                parallelism_factor: 1,
                memory_intensity: 0.3,
            },
            well_becoming_score: Some(WellBecomingScore(0.6)),
            required_gen: Gen(50),
        };

        let task2 = Task {
            id: 2,
            operation: vec![Instruction::Halt],
            dependencies: vec![1],
            estimated_execution_time: 30,
            characteristics: TaskCharacteristics {
                computation_type: ComputationType::GeneralPurpose,
                data_size: 256,
                parallelism_factor: 1,
                memory_intensity: 0.2,
            },
            well_becoming_score: Some(WellBecomingScore(0.7)),
            required_gen: Gen(30),
        };

        dag.tasks.push(task1);
        dag.tasks.push(task2);

        assert_eq!(dag.get_all_task_ids(), vec![1, 2]);
        assert!(dag.get_task(1).is_some());
        assert!(dag.get_task(3).is_none());
        assert!(dag.get_task_mut(1).is_some());
    }
}
