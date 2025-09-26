//! # VM Actor
//!
//! This crate defines the core `AutopoieticActor` trait that all actors in the VM
//! must implement. An Autopoietic Actor is self-producing and self-maintaining,
//! capable of processing messages, managing its own state, and evolving its DNA
//! in pursuit of higher Well-becoming (Φ).
//!
//! Each actor maintains its own encryption key and only discloses private data
//! through authorized message exchanges, ensuring data privacy and autonomy.

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::Mutex;
use vm_source_chain::SourceChain;
use vm_types::{
    ActorId, DnaFragment, Gen, Message, MessageBody, WellBecomingScore, StateChange,
    ActorEncryptionKey, EncryptedData, VmTime, BASE_LIFESPAN_IN_NANOS,
    CognitiveGraph, GnnCore, GnnFeatures, LifecycleStatus,
};
use vm_gnn::{ProgramInteractionHypergraph, DpoRule, NegativeApplicationCondition};

/// The core trait that defines an Autopoietic Actor.
///
/// All actors in the VM must implement this trait. It defines the basic
/// capabilities that enable self-production, self-maintenance, and evolution
/// towards Well-becoming.
#[async_trait]
pub trait AutopoieticActor: Send + Sync {
    /// Returns the unique identifier for this actor.
    fn actor_id(&self) -> &ActorId;

    /// Processes an incoming message and returns any outgoing messages.
    ///
    /// This is the main entry point for actor behavior. The actor should:
    /// 1. Process the message according to its current DNA
    /// 2. Update its internal state if necessary
    /// 3. Record the interaction in its source chain
    /// 4. Return any messages to send in response
    ///
    /// The method returns a vector of messages to send, which the runtime
    /// will handle asynchronously.
    async fn handle_message(&mut self, message: Message) -> Vec<Message>;

    /// Returns the current internal state of the actor.
    ///
    /// This state is used for monitoring, debugging, and Φ calculation.
    fn get_current_state(&self) -> serde_json::Value;

    /// Returns the actor's current DNA (genetic code).
    ///
    /// The DNA defines the actor's behavior, strategies, and goals.
    fn get_actor_dna(&self) -> Vec<DnaFragment>;

    /// Attempts to evolve the actor's DNA based on experience and Φ feedback.
    ///
    /// This method is called periodically by the runtime to allow the actor
    /// to improve itself. The actor should analyze its recent performance,
    /// identify areas for improvement, and modify its DNA accordingly.
    ///
    /// Returns true if the DNA was successfully evolved.
    async fn evolve_dna(&mut self, current_score: WellBecomingScore) -> bool;

    /// Calculates and returns the current WellBecomingScore for this actor.
    ///
    /// The WellBecomingScore is a composite metric representing the actor's contribution
    /// to the Well-becoming of the whole.
    fn calculate_well_becoming_score(&self) -> WellBecomingScore;

    /// Returns the actor's current gen level.
    fn get_gen(&self) -> Gen;

    /// Consumes the specified amount of gen from the actor's reserves.
    ///
    /// Returns true if the gen was successfully consumed (i.e., sufficient
    /// gen was available), false otherwise.
    fn consume_gen(&mut self, amount: Gen) -> bool;

    /// Adds gen to the actor's reserves.
    fn add_gen(&mut self, amount: Gen);

    /// Gracefully shuts down the actor.
    ///
    /// This method should clean up resources, save final state to the source
    /// chain, and prepare for termination.
    async fn shutdown(&mut self);

    /// Returns a reference to the actor's source chain.
    ///
    /// The source chain contains the actor's complete history and serves
    /// as the source of truth for its state and actions.
    fn source_chain(&self) -> &SourceChain;

    /// Returns the actor's age in nanoseconds.
    fn age(&self) -> VmTime;

    /// Returns the actor's total lifespan in nanoseconds.
    fn lifespan(&self) -> VmTime;

    /// Returns the actor's encryption key.
    ///
    /// This key is used to encrypt/decrypt the actor's private data.
    /// It should never be shared directly - only used through authorized message exchanges.
    fn encryption_key(&self) -> &ActorEncryptionKey;

    /// Handles a request for private data disclosure.
    ///
    /// This method is called when another actor requests access to this actor's
    /// private data through a message. The actor should validate the request
    /// and only disclose data if authorized.
    ///
    /// Returns encrypted data that can only be decrypted by the requesting actor,
    /// or None if the request is denied.
    async fn handle_data_request(&mut self, requester: &ActorId, request_type: &str) -> Option<EncryptedData>;

    /// Processes encrypted data received from another actor.
    ///
    /// This method decrypts and processes data that was previously requested
    /// from another actor. Returns the decrypted data or an error.
    async fn process_encrypted_data(&mut self, sender: &ActorId, encrypted_data: &EncryptedData) -> Result<Vec<u8>, String>;
}

/// A basic implementation of an Autopoietic Actor.
///
/// This struct provides common functionality that most actors will need,
/// such as source chain management, energy tracking, encryption, and basic message handling.
/// Specific actor types should embed this and override behavior as needed.
#[derive(Clone)]
pub struct BaseActor {
    pub actor_id: ActorId,
    pub source_chain: SourceChain,
    pub gen: Gen,
    pub lifecycle: LifecycleStatus,
    pub actor_dna: Vec<DnaFragment>,
    pub encryption_key: ActorEncryptionKey,
    pub birth_tick: VmTime,
    pub lifespan_ticks: VmTime,
    /// The actor's cognitive graph - its internal thinking structure
    pub cognitive_graph: CognitiveGraph,
    /// The actor's GNN core - for thinking and reasoning
    pub gnn_core: GnnCore,
    /// The actor's PIH (Program Interaction Hypergraph) for advanced graph operations
    pub pih: ProgramInteractionHypergraph,
}

impl BaseActor {
    /// Creates a new BaseActor with the given DNA.
    pub fn new(actor_dna: Vec<DnaFragment>) -> Self {
        let birth_time = VmTime(std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos());

        let genesis_payload = vm_types::EntryPayload::StateChangeEvent(StateChange {
            description: "genesis".to_string(),
            state_diff: serde_json::json!({
                "gen": 1000,
                "dna_fragments": actor_dna.len()
            }),
        });

        let mut source_chain = SourceChain::new(
            ActorId("temp".to_string()), // Will be set properly below
            genesis_payload,
        );

        let actor_id = source_chain.calculate_actor_id();
        source_chain.actor_id = actor_id.clone();

        // Create encryption key from actor ID for deterministic key generation
        let encryption_key = ActorEncryptionKey::from_actor_id(&actor_id);

        // Initialize cognitive graph with actor DNA
        let mut cognitive_graph = CognitiveGraph::new();
        // Create initial nodes based on DNA fragments
        for (i, dna_fragment) in actor_dna.iter().enumerate() {
            let node = vm_types::CognitiveNode {
                id: format!("dna_{}", i),
                kind: vm_types::CognitiveNodeKind::Concept,
                node_type: "dna_fragment".to_string(),
                entity_type: Some("dna_fragment".to_string()),
                attributes: {
                    let mut attrs = std::collections::HashMap::new();
                    attrs.insert("content".to_string(), serde_json::json!(dna_fragment.0));
                    attrs
                },
                cid: None,
                embedding: vec![0.0; 64], // Initial embedding
            };
            cognitive_graph.add_node(node);
        }

        // Initialize GNN core
        let gnn_core = GnnCore::default();

        // Initialize PIH (Program Interaction Hypergraph)
        let pih = ProgramInteractionHypergraph::new();

        BaseActor {
            actor_id,
            source_chain,
            gen: Gen(1000), // Starting gen
            lifecycle: LifecycleStatus::Generation,
            actor_dna,
            encryption_key,
            birth_tick: birth_time,
            lifespan_ticks: VmTime(BASE_LIFESPAN_IN_NANOS),
            cognitive_graph,
            gnn_core,
            pih,
        }
    }

    /// Records a state change in the source chain.
    pub fn record_state_change(&mut self, description: String, state_diff: serde_json::Value) {
        let state_change = StateChange {
            description,
            state_diff,
        };
        self.source_chain.append_entry(
            vm_types::EntryPayload::StateChangeEvent(state_change),
            VmTime(std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()),
        );
    }

    /// Records a sent message in the source chain.
    pub fn record_message_sent(&mut self, message: &Message) {
        self.source_chain.append_entry(
            vm_types::EntryPayload::MessageSent(message.clone()),
            VmTime(std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()),
        );
    }

    /// Records a received message in the source chain.
    pub fn record_message_received(&mut self, message: &Message) {
        self.source_chain.append_entry(
            vm_types::EntryPayload::MessageReceived(message.clone()),
            VmTime(std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()),
        );
    }

    /// Calculates WellBecomingScore based on current metrics.
    ///
    /// This is a basic implementation that can be overridden by specific actors.
    pub fn calculate_well_becoming_score_base(&self) -> WellBecomingScore {
        // Simple calculation: efficiency based on gen usage
        // In a real implementation, this would consider multiple metrics
        let efficiency = if self.gen.0 > 0 {
            1.0 / (10000.0 / self.gen.0 as f64).min(1.0)
        } else {
            0.0
        };

        WellBecomingScore(efficiency)
    }

    /// Encrypts data using the actor's encryption key.
    ///
    /// This is used internally by the actor to protect private data before
    /// storing it in the source chain or sharing it through messages.
    pub fn encrypt_data(&self, data: &[u8]) -> Result<EncryptedData, String> {
        self.encryption_key.encrypt(data)
    }

    /// Decrypts data using the actor's encryption key.
    ///
    /// This is used internally by the actor to access its own encrypted data.
    pub fn decrypt_data(&self, encrypted_data: &EncryptedData) -> Result<Vec<u8>, String> {
        self.encryption_key.decrypt(encrypted_data)
    }

    /// Creates encrypted data that can be decrypted by a specific actor.
    ///
    /// This method encrypts data with the target actor's public key (derived from their actor ID).
    /// The encrypted data can only be decrypted by the target actor.
    pub fn encrypt_for_actor(&self, target_actor_id: &ActorId, data: &[u8]) -> Result<EncryptedData, String> {
        let target_key = ActorEncryptionKey::from_actor_id(target_actor_id);
        target_key.encrypt(data)
    }

    /// Records an encrypted state change in the source chain.
    ///
    /// Private state changes are encrypted before being stored to maintain privacy.
    pub fn record_encrypted_state_change(&mut self, description: String, private_data: &[u8]) {
        let encrypted_data = self.encrypt_data(private_data).unwrap();
        let state_change = StateChange {
            description,
            state_diff: serde_json::json!({
                "encrypted": true,
                "data": encrypted_data
            }),
        };
        self.source_chain.append_entry(
            vm_types::EntryPayload::StateChangeEvent(state_change),
            VmTime(std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()),
        );
    }
}

/// A helper for creating actor implementations.
///
/// This macro generates boilerplate code for implementing the AutopoieticActor trait.
/// It assumes the actor struct has a `base` field of type `BaseActor`.
#[macro_export]
macro_rules! impl_autopoietic_actor {
    ($actor_type:ty) => {
        #[async_trait]
        impl AutopoieticActor for $actor_type {
            fn actor_id(&self) -> &ActorId {
                &self.base.actor_id
            }

            fn get_current_state(&self) -> serde_json::Value {
                serde_json::json!({
                    "gen": self.base.gen.0,
                    "lifecycle": self.base.lifecycle,
                    "dna_fragments": self.base.actor_dna.len(),
                    "source_chain_entries": self.base.source_chain.all_entries().len(),
                    "birth_tick": self.base.birth_tick.0,
                    "lifespan_ticks": self.base.lifespan_ticks.0,
                })
            }

            fn get_actor_dna(&self) -> Vec<DnaFragment> {
                self.base.actor_dna.clone()
            }

            fn calculate_well_becoming_score(&self) -> WellBecomingScore {
                self.base.calculate_well_becoming_score_base()
            }

            fn get_gen(&self) -> Gen {
                self.base.gen
            }

            fn consume_gen(&mut self, amount: Gen) -> bool {
                if self.base.gen.0 >= amount.0 {
                    self.base.gen.0 -= amount.0;
                    true
                } else {
                    false
                }
            }

            fn add_gen(&mut self, amount: Gen) {
                self.base.gen.0 += amount.0;
            }

            fn source_chain(&self) -> &SourceChain {
                &self.base.source_chain
            }

            fn age(&self) -> VmTime {
                let now = VmTime(std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_nanos());
                VmTime(now.0.saturating_sub(self.base.birth_tick.0))
            }

            fn lifespan(&self) -> VmTime {
                self.base.lifespan_ticks
            }

            fn encryption_key(&self) -> &ActorEncryptionKey {
                &self.base.encryption_key
            }

            async fn handle_data_request(&mut self, requester: &ActorId, request_type: &str) -> Option<EncryptedData> {
                // Basic implementation: only allow requests for public information
                // Specific actors should override this for their privacy policies
                match request_type {
                    "public_state" => {
                        let public_data = serde_json::to_vec(&self.get_current_state()).unwrap();
                        self.base.encrypt_for_actor(requester, &public_data).ok()
                    }
                    _ => None, // Deny private data requests by default
                }
            }

            async fn process_encrypted_data(&mut self, sender: &ActorId, encrypted_data: &EncryptedData) -> Result<Vec<u8>, String> {
                // Basic implementation: try to decrypt with our own key
                // In practice, this should validate that the data was intended for us
                self.base.decrypt_data(encrypted_data)
            }

            async fn shutdown(&mut self) {
                self.base.record_state_change(
                    "shutdown".to_string(),
                    serde_json::json!({"final_gen": self.base.gen.0})
                );
            }
        }
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    use vm_types::{Message, MessageBody};

    // A simple test actor
    struct TestActor {
        base: BaseActor,
    }

    impl TestActor {
        fn new() -> Self {
            let dna = vec![
                DnaFragment("strategy: test".to_string()),
                DnaFragment("goal: pass_tests".to_string()),
            ];
            TestActor {
                base: BaseActor::new(dna),
            }
        }
    }

    impl_autopoietic_actor!(TestActor);

    #[async_trait]
    impl AutopoieticActor for TestActor {
        async fn handle_message(&mut self, message: Message) -> Vec<Message> {
            self.base.record_message_received(&message);

            // === GRAPHICAL THINKING PROCESS ===
            // 1. Add the incoming message as a Percept node
            let percept_node = vm_types::CognitiveNode {
                id: format!("percept_{}", self.base.source_chain.len()),
                kind: vm_types::CognitiveNodeKind::Percept,
                node_type: "message".to_string(),
                entity_type: Some("message".to_string()),
                attributes: {
                    let mut attrs = std::collections::HashMap::new();
                    attrs.insert("from".to_string(), serde_json::json!(message.from.0));
                    attrs.insert("content".to_string(), serde_json::json!(message.body));
                    attrs
                },
                cid: None,
                embedding: vec![0.1; 64], // Initial embedding for the percept
            };
            self.base.cognitive_graph.add_node(percept_node);

            // 2. Extract features from the updated cognitive graph
            let features = self.extract_features_from_graph();

            // 3. Run GNN forward pass to update all embeddings
            let (updated_node_embeddings, updated_edge_embeddings) = self.base.gnn_core.forward(
                &self.base.cognitive_graph,
                &features
            );

            // Update node embeddings in the graph
            self.update_graph_embeddings(&updated_node_embeddings);

            // 4. Apply DPO rewriting rules to evolve the cognitive graph
            self.apply_dpo_rewriting(&message).await;

            // 5. Analyze the updated graph to determine response
            let action_nodes = self.identify_action_nodes(&updated_node_embeddings);

            // 6. Select the most activated action
            let response = if let Some(action_node) = action_nodes.first() {
                self.generate_response_from_action(action_node, &message).await
            } else {
                // Default response if no action is determined
                Message {
                    from: self.actor_id().clone(),
                    to: message.from.clone(),
                    body: MessageBody::Response {
                        result: Ok(b"thinking...".to_vec()),
                    },
                }
            };

            self.base.record_message_sent(&response);
            vec![response]
        }

        /// Extract features from the cognitive graph for GNN processing.
        fn extract_features_from_graph(&self) -> GnnFeatures {
            let mut node_features = std::collections::HashMap::new();
            let mut edge_features = std::collections::HashMap::new();

            // Extract node features
            for node in &self.base.cognitive_graph.nodes {
                let mut features = Vec::new();

                // Node kind features (one-hot encoding)
                match node.kind {
                    vm_types::CognitiveNodeKind::Val => features.extend(&[1.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
                    vm_types::CognitiveNodeKind::Obj => features.extend(&[0.0, 1.0, 0.0, 0.0, 0.0, 0.0]),
                    vm_types::CognitiveNodeKind::State => features.extend(&[0.0, 0.0, 1.0, 0.0, 0.0, 0.0]),
                    vm_types::CognitiveNodeKind::Ctrl => features.extend(&[0.0, 0.0, 0.0, 1.0, 0.0, 0.0]),
                    vm_types::CognitiveNodeKind::Concept => features.extend(&[0.0, 0.0, 0.0, 0.0, 1.0, 0.0]),
                    vm_types::CognitiveNodeKind::Action => features.extend(&[0.0, 0.0, 0.0, 0.0, 0.0, 1.0]),
                    vm_types::CognitiveNodeKind::Percept => features.extend(&[0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
                    vm_types::CognitiveNodeKind::Other => features.extend(&[0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
                }

                // Add node type features
                if node.node_type.contains("message") {
                    features.extend(&[1.0, 0.0, 0.0, 0.0]);
                } else if node.node_type.contains("dna_fragment") {
                    features.extend(&[0.0, 1.0, 0.0, 0.0]);
                } else {
                    features.extend(&[0.0, 0.0, 1.0, 0.0]);
                }

                node_features.insert(node.id.clone(), features);
            }

            // Simplified adjacency matrix and edge index (placeholder)
            let adjacency_matrix = vec![vec![0.0; self.base.cognitive_graph.nodes.len()]; self.base.cognitive_graph.nodes.len()];
            let edge_index = vec![vec![]; 2]; // [2, 0] - no edges for now

            GnnFeatures {
                node_features,
                edge_features,
                global_features: vec![self.base.cognitive_graph.nodes.len() as f32],
                adjacency_matrix,
                edge_index,
            }
        }

        /// Update embeddings in the cognitive graph.
        fn update_graph_embeddings(&mut self, updated_embeddings: &std::collections::HashMap<String, Vec<f32>>) {
            for node in &mut self.base.cognitive_graph.nodes {
                if let Some(embedding) = updated_embeddings.get(&node.id) {
                    node.embedding = embedding.clone();
                }
            }
        }

        /// Identify action nodes with high activation.
        fn identify_action_nodes(&self, node_embeddings: &std::collections::HashMap<String, Vec<f32>>) -> Vec<&vm_types::CognitiveNode> {
            let mut action_nodes = Vec::new();

            for node in &self.base.cognitive_graph.nodes {
                if node.kind == vm_types::CognitiveNodeKind::Action {
                    if let Some(embedding) = node_embeddings.get(&node.id) {
                        // Check if this action node is highly activated (simplified)
                        if embedding.iter().sum::<f32>() > 0.5 {
                            action_nodes.push(node);
                        }
                    }
                }
            }

            action_nodes
        }

        /// Apply DPO rewriting rules to evolve the cognitive graph.
        async fn apply_dpo_rewriting(&mut self, message: &Message) {
            // Create DPO rules based on the message content and current graph state
            let dpo_rules = self.create_dpo_rules_from_message(message);

            // Apply the rules safely using NACs (Negative Application Conditions)
            for rule in dpo_rules {
                if self.check_nacs(&rule) {
                    match self.base.pih.apply_rule(&rule) {
                        Ok(_) => {
                            // Successfully applied rule, update cognitive graph
                            self.update_cognitive_graph_from_pih();
                        }
                        Err(e) => {
                            // Rule application failed, record as learning opportunity
                            println!("DPO rule application failed: {:?}", e);
                        }
                    }
                }
            }
        }

        /// Create DPO rules based on message content.
        fn create_dpo_rules_from_message(&self, message: &Message) -> Vec<DpoRule> {
            // Simplified: create a basic rule that adds the message as a new concept
            let mut rules = Vec::new();

            // Example rule: Add message content as a new concept node
            if let MessageBody::Request { action, params } = &message.body {
                let mut lhs = vm_gnn::ProgramInteractionHypergraph::new();
                let mut rhs = vm_gnn::ProgramInteractionHypergraph::new();

                // Create a simple rule: LHS is empty (match any), RHS adds a concept node
                // For simplicity, we'll create a rule that can be applied to any graph
                let rule = DpoRule {
                    name: format!("message_concept_rule_{}", self.base.source_chain.len()),
                    description: format!("Rule to process message: {}", action),
                    lhs,
                    rhs,
                    nacs: Vec::new(),
                };
                rules.push(rule);
            }

            rules
        }

        /// Check Negative Application Conditions (NACs) before applying a rule.
        fn check_nacs(&self, rule: &DpoRule) -> bool {
            // Simplified: always allow rule application for now
            // In a full implementation, this would check for safety conditions
            true
        }

        /// Update cognitive graph from PIH after DPO rewriting.
        fn update_cognitive_graph_from_pih(&mut self) {
            // Simplified: for now, just sync the structures
            // In a full implementation, this would convert PIH changes to CognitiveGraph format
        }

        /// Generate a response based on an action node.
        async fn generate_response_from_action(&self, action_node: &vm_types::CognitiveNode, message: &Message) -> Message {
            // Simplified response generation based on action node attributes
            let response_content = match action_node.attributes.get("response_type") {
                Some(serde_json::Value::String(response_type)) => {
                    match response_type.as_str() {
                        "echo" => format!("echo: {}", message.body),
                        "acknowledge" => "received".to_string(),
                        "think" => "thinking...".to_string(),
                        _ => "processing...".to_string(),
                    }
                }
                _ => "processing...".to_string(),
            };

            Message {
                from: self.actor_id().clone(),
                to: message.from.clone(),
                body: MessageBody::Response {
                    result: Ok(response_content.into_bytes()),
                },
            }
        }

        async fn evolve_dna(&mut self, _current_score: WellBecomingScore) -> bool {
            // Simple evolution: add a new DNA fragment
            self.base.actor_dna.push(DnaFragment("evolved_trait".to_string()));
            true
        }
    }

    #[tokio::test]
    async fn test_actor_creation() {
        let actor = TestActor::new();
        assert!(!actor.actor_id().0.is_empty());
        assert_eq!(actor.get_gen(), Gen(1000));
        assert_eq!(actor.get_actor_dna().len(), 2);
    }

    #[tokio::test]
    async fn test_message_handling() {
        let mut actor = TestActor::new();
        let original_gen = actor.get_gen();

        let message = Message {
            from: ActorId("sender".to_string()),
            to: actor.actor_id().clone(),
            body: MessageBody::Request {
                action: "test".to_string(),
                params: vec![],
            },
        };

        let responses = actor.handle_message(message).await;

        assert_eq!(responses.len(), 1);
        assert_eq!(responses[0].from, *actor.actor_id());
        // Gen should not change for this simple operation
        assert_eq!(actor.get_gen(), original_gen);
    }

    #[tokio::test]
    async fn test_gen_management() {
        let mut actor = TestActor::new();

        assert!(actor.consume_gen(Gen(100)));
        assert_eq!(actor.get_gen(), Gen(900));

        actor.add_gen(Gen(50));
        assert_eq!(actor.get_gen(), Gen(950));

        // Cannot consume more gen than available
        assert!(!actor.consume_gen(Gen(1000)));
        assert_eq!(actor.get_gen(), Gen(950));
    }

    #[tokio::test]
    async fn test_dna_evolution() {
        let mut actor = TestActor::new();
        let original_dna_len = actor.get_actor_dna().len();

        let evolved = actor.evolve_dna(WellBecomingScore(0.8)).await;
        assert!(evolved);
        assert_eq!(actor.get_actor_dna().len(), original_dna_len + 1);
    }

    #[tokio::test]
    async fn test_actor_age_and_lifespan() {
        let actor = TestActor::new();
        assert_eq!(actor.lifespan().0, BASE_LIFESPAN_IN_NANOS);
        // Age is now dependent on real time, so we can only check for non-negativity
        assert!(actor.age().0 >= 0);
        
        // Let's check if age increases over a small duration
        let age1 = actor.age();
        std::thread::sleep(std::time::Duration::from_millis(10));
        let age2 = actor.age();
        assert!(age2.0 > age1.0);
    }

    #[tokio::test]
    async fn test_encryption_key_generation() {
        let actor = TestActor::new();

        // Actor should have a deterministic encryption key based on actor ID
        let key1 = actor.encryption_key();
        let key2 = ActorEncryptionKey::from_actor_id(actor.actor_id());
        assert_eq!(key1.0, key2.0);
    }

    #[tokio::test]
    async fn test_data_encryption() {
        let actor = TestActor::new();
        let test_data = b"Hello, encrypted world!";

        // Encrypt data
        let encrypted = actor.base.encrypt_data(test_data).unwrap();

        // Decrypt data
        let decrypted = actor.base.decrypt_data(&encrypted).unwrap();

        assert_eq!(decrypted, test_data);
    }

    #[tokio::test]
    async fn test_encrypted_for_actor() {
        let actor1 = TestActor::new();
        let actor2 = TestActor::new();
        let test_data = b"Secret message for actor2";

        // Actor1 encrypts data for actor2
        let encrypted = actor1.base.encrypt_for_actor(actor2.actor_id(), test_data).unwrap();

        // Actor2 should be able to decrypt it
        let decrypted = actor2.base.decrypt_data(&encrypted).unwrap();

        assert_eq!(decrypted, test_data);

        // Actor1 should not be able to decrypt it with their own key
        assert!(actor1.base.decrypt_data(&encrypted).is_err());
    }

    #[tokio::test]
    async fn test_data_request_handling() {
        let mut actor = TestActor::new();
        let requester = ActorId("requester_actor".to_string());

        // Request public state
        let encrypted_data = actor.handle_data_request(&requester, "public_state").await;
        assert!(encrypted_data.is_some());

        // Request private data (should be denied by default)
        let private_data = actor.handle_data_request(&requester, "private_dna").await;
        assert!(private_data.is_none());
    }

    #[tokio::test]
    async fn test_encrypted_state_change() {
        let mut actor = TestActor::new();
        let private_data = b"This is private information";

        let initial_entries = actor.source_chain().all_entries().len();

        actor.base.record_encrypted_state_change(
            "private_update".to_string(),
            private_data
        );

        let final_entries = actor.source_chain().all_entries().len();
        assert_eq!(final_entries, initial_entries + 1);

        // The entry should contain encrypted data
        let latest_entry = actor.source_chain().latest_entry();
        if let vm_types::EntryPayload::StateChangeEvent(state_change) = &latest_entry.payload {
            assert_eq!(state_change.description, "private_update");
            assert!(state_change.state_diff.get("encrypted").unwrap().as_bool().unwrap());
        } else {
            panic!("Expected StateChangeEvent");
        }
    }
}
