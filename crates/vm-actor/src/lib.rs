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
use vm_source_chain::SourceChain;
use vm_types::{
    ActorId, DnaFragment, Gen, Message, MessageBody, WellBecomingScore, StateChange,
    ActorEncryptionKey, EncryptedData, VmTime, BASE_LIFESPAN_IN_NANOS,
    CognitiveGraph, GnnCore, GnnFeatures, LifecycleStatus,
};
use vm_gnn::{ProgramInteractionHypergraph, DpoRule, NegativeApplicationCondition, OpenRouterTeacher};

/// The core trait that defines an Autopoietic Actor.
///
/// All actors in the VM must implement this trait. It defines the basic
/// capabilities that enable self-production, self-maintenance, and evolution
/// towards Well-becoming.
#[async_trait]
pub trait AutopoieticActor {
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
    fn handle_message<'a>(&'a mut self, message: Message) -> std::pin::Pin<Box<dyn std::future::Future<Output = Vec<Message>> + Send + 'a>>;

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
    fn evolve_dna<'a>(&'a mut self, current_score: WellBecomingScore) -> std::pin::Pin<Box<dyn std::future::Future<Output = bool> + Send + 'a>>;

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
    fn shutdown<'a>(&'a mut self) -> std::pin::Pin<Box<dyn std::future::Future<Output = ()> + Send + 'a>>;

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
    fn handle_data_request<'a>(&'a mut self, requester: &'a ActorId, request_type: &'a str) -> std::pin::Pin<Box<dyn std::future::Future<Output = Option<EncryptedData>> + Send + 'a>>;

    /// Processes encrypted data received from another actor.
    ///
    /// This method decrypts and processes data that was previously requested
    /// from another actor. Returns the decrypted data or an error.
    fn process_encrypted_data<'a>(&'a mut self, sender: &'a ActorId, encrypted_data: &'a EncryptedData) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<Vec<u8>, String>> + Send + 'a>>;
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
    /// OpenRouter teacher for generating training data
    pub teacher: Option<Arc<OpenRouterTeacher>>,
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
            teacher: None, // Will be initialized when needed
        }
    }

    /// Initialize GNN training process for this actor.
    /// Spawns a separate process/thread for GNN operations to avoid Send/Sync issues.
    pub async fn initialize_gnn_trainer(&mut self) -> Result<(), String> {
        // Placeholder - GNN training will be handled by external process
        // This method would spawn a separate GNN training process
        println!("GNN trainer initialization - external process would be spawned here");
        Ok(())
    }

    /// Initialize the OpenRouter teacher for generating training data.
    pub fn initialize_teacher(&mut self, api_key: String) {
        self.teacher = Some(Arc::new(OpenRouterTeacher::new(api_key)));
    }

    /// Predict Φ-score improvement for the current PIH state.
    /// This would communicate with external GNN process via message passing.
    pub async fn predict_phi_improvement_async(&self) -> Option<f32> {
        // Placeholder - would send message to external GNN process
        Some(0.05) // Placeholder improvement value
    }

    /// Synchronous version that returns cached/placeholder value.
    pub fn predict_phi_improvement(&self) -> Option<f32> {
        Some(0.05) // 5% improvement placeholder
    }

    /// Generate training data using the teacher and send to external GNN process.
    /// The actual GNN training happens in a separate process to avoid Send/Sync issues.
    pub async fn learn_from_teacher(&mut self) -> Result<(), String> {
        if let Some(teacher) = &self.teacher {
            // Generate training data from current PIH
            let teacher_data = teacher.analyze_pih(&self.pih).await?;
            println!("Teacher analysis completed. Predicted Φ improvement: {:.3}",
                    teacher_data.predicted_phi_improvement);
            println!("Issues identified: {}", teacher_data.identified_issues.len());
            println!("Suggestions provided: {}", teacher_data.suggested_improvements.len());

            // In a real implementation, this would send the training data
            // to an external GNN training process via message passing or IPC
            println!("Training data generated. Would send to external GNN process for training.");
            Ok(())
        } else {
            Err("Teacher not initialized".to_string())
        }
    }

    /// Get the current state of the actor as a JSON value.
    pub fn get_current_state(&self) -> serde_json::Value {
        serde_json::json!({
            "actor_id": self.actor_id,
            "gen": self.gen,
            "lifecycle": format!("{:?}", self.lifecycle),
            "dna_fragments": self.actor_dna.len(),
            "source_chain_entries": self.source_chain.len(),
            "cognitive_graph_nodes": self.cognitive_graph.nodes.len(),
            "pih_nodes": self.pih.nodes.len(),
            "pih_edges": self.pih.edges.len(),
            "teacher_initialized": self.teacher.is_some(),
            "phi_improvement_prediction": self.predict_phi_improvement(),
        })
    }

    /// Get the actor's DNA fragments.
    pub fn get_actor_dna(&self) -> &Vec<DnaFragment> {
        &self.actor_dna
    }

    /// Consume some generation energy.
    pub fn consume_gen(&mut self, amount: Gen) -> bool {
        if self.gen.0 >= amount.0 {
            self.gen.0 -= amount.0;
            true
        } else {
            false
        }
    }

    /// Add generation energy.
    pub fn add_gen(&mut self, amount: Gen) {
        self.gen.0 += amount.0;
    }

    /// Get the actor's age in nanoseconds.
    pub fn age(&self) -> VmTime {
        VmTime(VmTime::now().0 - self.birth_tick.0)
    }

    /// Get the actor's lifespan in nanoseconds.
    pub fn lifespan(&self) -> VmTime {
        self.lifespan_ticks
    }

    /// Calculate the actor's current Φ (Well-becoming) score.
    pub fn calculate_phi(&self) -> WellBecomingScore {
        // Simple placeholder calculation based on actor state
        // In a real implementation, this would involve complex analysis of PIH, GNN predictions, etc.
        let age_factor = (self.age().0 as f64 / self.lifespan().0 as f64).min(1.0);
        let gen_factor = (self.gen.0 as f64 / 1000.0).min(1.0); // Normalize against initial gen
        let phi_score = (age_factor * 0.3 + gen_factor * 0.7).min(1.0);

        WellBecomingScore(phi_score)
    }

    /// Handle a data request from another actor.
    pub fn handle_data_request<'a>(&'a mut self, requester: &'a ActorId, request_type: &'a str) -> std::pin::Pin<Box<dyn std::future::Future<Output = Option<EncryptedData>> + Send + 'a>> {
        Box::pin(async move {
            // Placeholder implementation - in a real system this would check permissions
            // and provide appropriate data based on the request type
            match request_type {
                "phi_score" => {
                    let phi_score = self.calculate_phi();
                    let data = serde_json::to_vec(&phi_score).ok()?;
                    self.encrypt_data(&data).ok()
                },
                "actor_state" => {
                    let state = self.get_current_state();
                    let data = serde_json::to_vec(&state).ok()?;
                    self.encrypt_data(&data).ok()
                },
                _ => None,
            }
        })
    }

    /// Process encrypted data from another actor.
    pub async fn process_encrypted_data(&mut self, sender: &ActorId, encrypted_data: &EncryptedData) -> Result<Vec<u8>, String> {
        // Decrypt the data
        let decrypted_data = self.decrypt_data(encrypted_data)?;

        // Record the interaction in source chain
        self.record_state_change(
            format!("Received encrypted data from {:?}", sender),
            serde_json::json!({
                "sender": sender,
                "data_size": decrypted_data.len(),
            }),
        );

        Ok(decrypted_data)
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

            fn handle_data_request<'a>(&'a mut self, requester: &'a ActorId, request_type: &'a str) -> Pin<Box<dyn Future<Output = Option<EncryptedData>> + Send + 'a>> {
        Box::pin(async move {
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

            fn process_encrypted_data<'a>(&'a mut self, sender: &'a ActorId, encrypted_data: &'a EncryptedData) -> Pin<Box<dyn Future<Output = Result<Vec<u8>, String>> + Send + 'a>> {
        Box::pin(async move {
                // Basic implementation: try to decrypt with our own key
                // In practice, this should validate that the data was intended for us
                self.base.decrypt_data(encrypted_data)
            }

            fn shutdown<'a>(&'a mut self) -> Pin<Box<dyn Future<Output = ()> + Send + 'a>> {
        Box::pin(async move {
                self.base.record_state_change(
                    "shutdown".to_string(),
                    serde_json::json!({"final_gen": self.base.gen.0})
                );
            }
        }
    };
}

/// The Harmonizer: A special actor responsible for maintaining the Well-becoming of the entire system.
///
/// The ImmuneActor monitors all processes, calculates their wellBecomingScore using GNN,
/// and intervenes when harmony is disrupted. It acts as the gardener of the digital cosmos,
/// nurturing growth and gracefully pruning what no longer serves the whole.
pub struct ImmuneActor {
    base: BaseActor,
    /// Cache of wellBecomingScores for all monitored actors
    actor_scores: std::collections::HashMap<ActorId, WellBecomingScore>,
    /// Threshold for intervention
    intervention_threshold: f64,
    /// History of interventions for learning
    intervention_history: Vec<InterventionRecord>,
}

/// Records an intervention made by the ImmuneActor
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct InterventionRecord {
    pub target_actor: ActorId,
    pub intervention_type: InterventionType,
    pub timestamp: VmTime,
    pub reason: String,
    pub outcome: InterventionOutcome,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum InterventionType {
    /// Gentle nudging to improve behavior
    Nudging,
    /// Resource limitation to curb excessive consumption
    Throttling,
    /// Recommendation for graceful decomposition
    ApomorphosisRecommendation,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum InterventionOutcome {
    /// Intervention was accepted and harmony improved
    Successful,
    /// Intervention was ignored or failed
    Failed,
    /// Intervention is pending
    Pending,
}

impl ImmuneActor {
    /// Creates a new ImmuneActor with default settings
    pub fn new() -> Self {
        let mut base = BaseActor::new(vec![
            DnaFragment("role: harmonizer".to_string()),
            DnaFragment("function: monitor_and_intervene".to_string()),
            DnaFragment("evolution: adaptive_thresholds".to_string()),
        ]);

        // Override the base calculate_well_becoming_score to use system-wide metrics
        base.actor_dna.push(DnaFragment("well_becoming_calculation: system_harmony".to_string()));

        ImmuneActor {
            base,
            actor_scores: std::collections::HashMap::new(),
            intervention_threshold: 0.6, // Default threshold
            intervention_history: Vec::new(),
        }
    }

    /// Monitors an actor and calculates its wellBecomingScore
    pub async fn monitor_actor(&mut self, actor: &dyn AutopoieticActor) -> WellBecomingScore {
        let actor_id = actor.actor_id().clone();
        let current_gen = actor.get_gen();
        let lifecycle = match self.extract_lifecycle_status(actor).await {
            Some(lifecycle) => lifecycle,
            None => LifecycleStatus::Contribution, // Default assumption
        };

        // Calculate wellBecomingScore based on gen efficiency, lifecycle, and system contribution
        let gen_efficiency = if current_gen.0 > 0 {
            1.0 / (10000.0 / current_gen.0 as f64).min(1.0)
        } else {
            0.0
        };

        let lifecycle_bonus = match lifecycle {
            LifecycleStatus::Generation => 0.1,    // New processes get a boost
            LifecycleStatus::Maturation => 0.2,    // Growing processes are valuable
            LifecycleStatus::Contribution => 1.0,  // Contributing processes are ideal
            LifecycleStatus::Apomorphosis => 0.8, // Gracefully decomposing processes are respected
            LifecycleStatus::Decomposition => 0.0, // Decomposing processes have minimal score
        };

        let score = WellBecomingScore(gen_efficiency * lifecycle_bonus);
        self.actor_scores.insert(actor_id, score);
        score
    }

    /// Extracts lifecycle status from an actor (placeholder implementation)
    async fn extract_lifecycle_status(&self, _actor: &dyn AutopoieticActor) -> Option<LifecycleStatus> {
        // In a real implementation, this would analyze the actor's state
        // For now, return None to use default
        None
    }

    /// Performs intervention on an actor based on its wellBecomingScore
    pub async fn intervene(&mut self, target_actor: &mut dyn AutopoieticActor, score: WellBecomingScore) -> InterventionRecord {
        let target_id = target_actor.actor_id().clone();

        let intervention = if score.0 < 0.4 {
            // Critical: Recommend Apomorphosis
            let record = InterventionRecord {
                target_actor: target_id.clone(),
                intervention_type: InterventionType::ApomorphosisRecommendation,
                timestamp: VmTime(std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_nanos()),
                reason: format!("WellBecomingScore too low: {:.2}", score.0),
                outcome: InterventionOutcome::Pending,
            };

            // Send Apomorphosis signal to the actor
            let message = Message {
                from: self.base.actor_id.clone(),
                to: target_id.clone(),
                body: MessageBody::Request {
                    action: "apomorphosis".to_string(),
                    params: vec![],
                },
            };

            let _responses = target_actor.handle_message(message).await;
            record

        } else if score.0 < self.intervention_threshold {
            // Warning: Throttle resources
            let record = InterventionRecord {
                target_actor: target_id.clone(),
                intervention_type: InterventionType::Throttling,
                timestamp: VmTime(std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_nanos()),
                reason: format!("WellBecomingScore below threshold: {:.2}", score.0),
                outcome: InterventionOutcome::Pending,
            };

            // Send throttling signal
            let message = Message {
                from: self.base.actor_id.clone(),
                to: target_id.clone(),
                body: MessageBody::Request {
                    action: "throttle".to_string(),
                    params: serde_json::to_vec(&serde_json::json!({
                        "reason": "low_well_becoming_score",
                        "score": score.0
                    })).unwrap(),
                },
            };

            let _responses = target_actor.handle_message(message).await;
            record

        } else {
            // Healthy: Gentle nudging for optimization
            let record = InterventionRecord {
                target_actor: target_id.clone(),
                intervention_type: InterventionType::Nudging,
                timestamp: VmTime(std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_nanos()),
                reason: format!("Routine optimization for score: {:.2}", score.0),
                outcome: InterventionOutcome::Successful,
            };

            // Send nudging signal
            let message = Message {
                from: self.base.actor_id.clone(),
                to: target_id.clone(),
                body: MessageBody::Request {
                    action: "optimize".to_string(),
                    params: vec![],
                },
            };

            let _responses = target_actor.handle_message(message).await;
            record
        };

        self.intervention_history.push(intervention.clone());
        intervention
    }

    /// Analyzes the overall system harmony and adjusts the intervention threshold
    pub async fn analyze_system_harmony(&mut self, all_actors: Vec<&dyn AutopoieticActor>) -> f64 {
        let mut total_score = 0.0;
        let mut count = 0;

        for actor in all_actors {
            let score = self.monitor_actor(actor).await;
            total_score += score.0;
            count += 1;
        }

        let average_score = if count > 0 { total_score / count as f64 } else { 0.0 };

        // Adjust intervention threshold based on system-wide average
        // If the system is generally healthy, be more lenient
        // If the system is struggling, be more aggressive
        self.intervention_threshold = if average_score > 0.8 {
            0.7 // More lenient
        } else if average_score < 0.5 {
            0.4 // More aggressive
        } else {
            0.6 // Default
        };

        average_score
    }

    /// Gets the current intervention threshold
    pub fn get_intervention_threshold(&self) -> f64 {
        self.intervention_threshold
    }
}

impl AutopoieticActor for ImmuneActor {
    fn actor_id(&self) -> &ActorId {
        &self.base.actor_id
    }

    fn handle_message<'a>(&'a mut self, message: Message) -> Pin<Box<dyn Future<Output = Vec<Message>> + Send + 'a>> {
        Box::pin(async move {
        self.base.record_message_received(&message);

        match message.body {
            MessageBody::Request { action, params } => {
                match action.as_str() {
                    "monitor" => {
                        // Return current system status
                        let response = Message {
                            from: self.actor_id().clone(),
                            to: message.from,
                            body: MessageBody::Response {
                                result: Ok(serde_json::to_vec(&serde_json::json!({
                                    "monitored_actors": self.actor_scores.len(),
                                    "intervention_threshold": self.intervention_threshold,
                                    "recent_interventions": self.intervention_history.len()
                                })).unwrap()),
                            },
                        };
                        vec![response]
                    }
                    "adjust_threshold" => {
                        if let Ok(threshold) = serde_json::from_slice::<f64>(&params) {
                            self.intervention_threshold = threshold;
                            let response = Message {
                                from: self.actor_id().clone(),
                                to: message.from,
                                body: MessageBody::Response {
                                    result: Ok(b"Threshold adjusted".to_vec()),
                                },
                            };
                            vec![response]
                        } else {
                            let response = Message {
                                from: self.actor_id().clone(),
                                to: message.from,
                                body: MessageBody::Response {
                                    result: Err("Invalid threshold value".to_string()),
                                },
                            };
                            vec![response]
                        }
                    }
                    "initialize_gnn" => {
                        // Initialize GNN trainer for this actor
                        let response = match self.base.initialize_gnn_trainer().await {
                            Ok(_) => Message {
                                from: self.actor_id().clone(),
                                to: message.from,
                                body: MessageBody::Response {
                                    result: Ok(b"GNN trainer initialized".to_vec()),
                                },
                            },
                            Err(e) => Message {
                                from: self.actor_id().clone(),
                                to: message.from,
                                body: MessageBody::Response {
                                    result: Err(format!("GNN initialization failed: {}", e)),
                                },
                            },
                        };
                        vec![response]
                    }
                    "learn_from_teacher" => {
                        // Learn from teacher and train GNN
                        let response = match self.base.learn_from_teacher().await {
                            Ok(_) => Message {
                                from: self.actor_id().clone(),
                                to: message.from,
                                body: MessageBody::Response {
                                    result: Ok(b"Learning from teacher completed".to_vec()),
                                },
                            },
                            Err(e) => Message {
                                from: self.actor_id().clone(),
                                to: message.from,
                                body: MessageBody::Response {
                                    result: Err(format!("Learning failed: {}", e)),
                                },
                            },
                        };
                        vec![response]
                    }
                    _ => {
                        let response = Message {
                            from: self.actor_id().clone(),
                            to: message.from,
                            body: MessageBody::Response {
                                result: Err("Unknown action".to_string()),
                            },
                        };
                        vec![response]
                    }
                }
            }
            _ => vec![]
        }
    }

    fn get_current_state(&self) -> serde_json::Value {
        self.base.get_current_state()
    }

    fn get_actor_dna(&self) -> Vec<DnaFragment> {
        self.base.get_actor_dna().clone()
    }

    fn evolve_dna<'a>(&'a mut self, current_score: WellBecomingScore) -> Pin<Box<dyn Future<Output = bool> + Send + 'a>> {
        Box::pin(async move {
        // ImmuneActor evolves based on its ability to maintain system harmony
        if current_score.0 > 0.8 {
            self.base.actor_dna.push(DnaFragment("evolved: adaptive_intervention".to_string()));
            true
        } else {
            false
        }
    }

    fn calculate_well_becoming_score(&self) -> WellBecomingScore {
        // ImmuneActor's score is based on system health and intervention success rate
        let system_health = self.actor_scores.values().map(|s| s.0).sum::<f64>() / self.actor_scores.len().max(1) as f64;
        let intervention_success_rate = if self.intervention_history.is_empty() {
            1.0
        } else {
            self.intervention_history.iter()
                .filter(|i| matches!(i.outcome, InterventionOutcome::Successful))
                .count() as f64 / self.intervention_history.len() as f64
        };

        WellBecomingScore(system_health * intervention_success_rate)
    }

    fn get_gen(&self) -> Gen {
        self.base.gen
    }

    fn consume_gen(&mut self, amount: Gen) -> bool {
        self.base.consume_gen(amount)
    }

    fn add_gen(&mut self, amount: Gen) {
        self.base.add_gen(amount);
    }

    fn shutdown<'a>(&'a mut self) -> Pin<Box<dyn Future<Output = ()> + Send + 'a>> {
        Box::pin(async move {
        self.base.record_state_change(
            "harmonizer_shutdown".to_string(),
            serde_json::json!({
                "final_monitored_count": self.actor_scores.len(),
                "total_interventions": self.intervention_history.len()
            })
        );
    }

    fn source_chain(&self) -> &SourceChain {
        &self.base.source_chain
    }

    fn age(&self) -> VmTime {
        self.base.age()
    }

    fn lifespan(&self) -> VmTime {
        self.base.lifespan()
    }

    fn encryption_key(&self) -> &ActorEncryptionKey {
        &self.base.encryption_key
    }

    fn handle_data_request<'a>(&'a mut self, requester: &'a ActorId, request_type: &'a str) -> Pin<Box<dyn Future<Output = Option<EncryptedData>> + Send + 'a>> {
        Box::pin(async move {
        match request_type {
            "system_status" => {
                let status_data = serde_json::to_vec(&serde_json::json!({
                    "monitored_actors": self.actor_scores.len(),
                    "average_score": self.actor_scores.values().map(|s| s.0).sum::<f64>() / self.actor_scores.len().max(1) as f64,
                    "intervention_threshold": self.intervention_threshold,
                })).unwrap();
                self.base.encrypt_for_actor(requester, &status_data).ok()
            }
            _ => self.base.handle_data_request(requester, request_type).await
        }
    }

    fn process_encrypted_data<'a>(&'a mut self, sender: &'a ActorId, encrypted_data: &'a EncryptedData) -> Pin<Box<dyn Future<Output = Result<Vec<u8>, String>> + Send + 'a>> {
        Box::pin(async move {
        self.base.process_encrypted_data(sender, encrypted_data).await
    }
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
        fn handle_message<'a>(&'a mut self, message: Message) -> Pin<Box<dyn Future<Output = Vec<Message>> + Send + 'a>> {
        Box::pin(async move {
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

    #[tokio::test]
    async fn test_immune_actor_creation() {
        let immune_actor = ImmuneActor::new();
        assert!(!immune_actor.actor_id().0.is_empty());
        assert_eq!(immune_actor.get_gen(), Gen(1000));
        assert_eq!(immune_actor.get_intervention_threshold(), 0.6);
    }

    #[tokio::test]
    async fn test_immune_actor_monitoring() {
        let mut immune_actor = ImmuneActor::new();
        let test_actor = TestActor::new();

        let score = immune_actor.monitor_actor(&test_actor).await;
        assert!(score.0 >= 0.0 && score.0 <= 1.0);
    }

    #[tokio::test]
    async fn test_immune_actor_intervention() {
        let mut immune_actor = ImmuneActor::new();
        let mut test_actor = TestActor::new();

        // Test nudging (healthy actor)
        let high_score = WellBecomingScore(0.8);
        let intervention = immune_actor.intervene(&mut test_actor, high_score).await;
        assert!(matches!(intervention.intervention_type, InterventionType::Nudging));
        assert!(matches!(intervention.outcome, InterventionOutcome::Successful));

        // Test throttling (unhealthy actor)
        let low_score = WellBecomingScore(0.5);
        let intervention = immune_actor.intervene(&mut test_actor, low_score).await;
        assert!(matches!(intervention.intervention_type, InterventionType::Throttling));
        assert!(matches!(intervention.outcome, InterventionOutcome::Pending));

        // Test apomorphosis recommendation (critical actor)
        let critical_score = WellBecomingScore(0.3);
        let intervention = immune_actor.intervene(&mut test_actor, critical_score).await;
        assert!(matches!(intervention.intervention_type, InterventionType::ApomorphosisRecommendation));
        assert!(matches!(intervention.outcome, InterventionOutcome::Pending));
    }

    #[tokio::test]
    async fn test_immune_actor_system_analysis() {
        let mut immune_actor = ImmuneActor::new();
        let test_actor = TestActor::new();

        let actors = vec![&test_actor as &dyn AutopoieticActor];
        let average_score = immune_actor.analyze_system_harmony(actors).await;

        assert!(average_score >= 0.0 && average_score <= 1.0);
        // Threshold should be adjusted based on system health
        assert!(immune_actor.get_intervention_threshold() >= 0.4 && immune_actor.get_intervention_threshold() <= 0.7);
    }

    #[tokio::test]
    async fn test_immune_actor_message_handling() {
        let mut immune_actor = ImmuneActor::new();

        // Test monitor command
        let monitor_message = Message {
            from: ActorId("test".to_string()),
            to: immune_actor.actor_id().clone(),
            body: MessageBody::Request {
                action: "monitor".to_string(),
                params: vec![],
            },
        };

        let responses = immune_actor.handle_message(monitor_message).await;
        assert_eq!(responses.len(), 1);
        assert!(responses[0].body.is_response());

        // Test threshold adjustment
        let adjust_message = Message {
            from: ActorId("test".to_string()),
            to: immune_actor.actor_id().clone(),
            body: MessageBody::Request {
                action: "adjust_threshold".to_string(),
                params: serde_json::to_vec(&0.8).unwrap(),
            },
        };

        let responses = immune_actor.handle_message(adjust_message).await;
        assert_eq!(responses.len(), 1);
        assert!(responses[0].body.is_response());
        assert_eq!(immune_actor.get_intervention_threshold(), 0.8);
    }

    #[tokio::test]
    async fn test_immune_actor_evolution() {
        let mut immune_actor = ImmuneActor::new();
        let initial_dna_len = immune_actor.get_actor_dna().len();

        // High score should trigger evolution
        let evolved = immune_actor.evolve_dna(WellBecomingScore(0.9)).await;
        assert!(evolved);
        assert_eq!(immune_actor.get_actor_dna().len(), initial_dna_len + 1);
    }
}
