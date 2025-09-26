//! # Base Actor Implementation
//!
//! This crate provides a basic implementation of the AutopoieticActor trait.
//! Following SOLID principles, it implements all required interfaces with
//! clear separation of concerns.

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::pin::Pin;
use std::future::Future;
use std::collections::HashMap;
use vm_types::{
    ActorId, Message, MessageBody, WellBecomingScore, DnaFragment, Gen,
    VmTime, EncryptedData
};
use vm_source_chain::SourceChain;
use vm_gnn::{ProgramInteractionHypergraph, TeacherData};
use actors_interfaces::*;
use actors_core::*;
use actors_gnn_service::{GnnServiceClient, GnnServiceMessage, GnnServiceResponse};

/// Base actor implementation.
/// Open-Closed Principle: Extensible through composition
pub struct BaseActor {
    /// Actor identity
    actor_id: ActorId,
    /// Source chain for immutable history
    source_chain: SourceChain,
    /// Actor state
    state: ActorState,
    /// Program Interaction Hypergraph
    pih: ProgramInteractionHypergraph,
    /// DNA fragments
    dna: Vec<DnaFragment>,
    /// Encryption manager
    encryption: EncryptionManager,
    /// GNN service address (for external process connection)
    gnn_service_addr: Option<String>,
    /// Teacher service address (for external process connection)
    teacher_service_addr: Option<String>,
}

impl BaseActor {
    /// Creates a new base actor
    pub fn new(dna: Vec<DnaFragment>, config: ActorConfig) -> Result<Self, String> {
        let actor_id = ActorId::generate(); // Assuming ActorId has generate method
        let state = ActorState::new(config);
        let pih = ProgramInteractionHypergraph::new();

        let genesis_payload = vm_types::EntryPayload::StateChangeEvent(vm_types::StateChange {
            description: "genesis".to_string(),
            state_diff: serde_json::json!({
                "gen": state.gen.0,
                "dna_fragments": dna.len()
            }),
        });

        let source_chain = SourceChain::new(
            actor_id.clone(),
            genesis_payload,
        );

        let encryption = EncryptionManager::new(&actor_id);

        Ok(Self {
            actor_id,
            source_chain,
            state,
            pih,
            dna,
            encryption,
            gnn_service_addr: None,
            teacher_service_addr: None,
        })
    }

    /// Sets the external GNN service address
    pub fn set_gnn_service_addr(&mut self, addr: &str) {
        self.gnn_service_addr = Some(addr.to_string());
    }

    /// Sets the external teacher service address
    pub fn set_teacher_service_addr(&mut self, addr: &str) {
        self.teacher_service_addr = Some(addr.to_string());
    }

    /// Initializes learning with external services
    pub async fn initialize_external_learning(&mut self) -> Result<(), String> {
        // GNN service initialization is handled separately
        // This method can be extended for additional initialization logic
        Ok(())
    }

    /// Internal method to record state changes
    fn record_state_change(&mut self, description: String, state_diff: serde_json::Value) {
        self.state.update_activity();

        let payload = vm_types::EntryPayload::StateChangeEvent(vm_types::StateChange {
            description,
            state_diff,
        });

        let timestamp = VmTime::now();
        self.source_chain.append_entry(payload, timestamp);
    }

    /// Calculates current Φ-score
    fn calculate_phi(&self) -> WellBecomingScore {
        lifecycle::calculate_phi_score(&self.state)
    }
}

// ActorIdentity implementation
#[async_trait]
impl ActorIdentity for BaseActor {
    fn actor_id(&self) -> &ActorId {
        &self.actor_id
    }

    fn get_gen(&self) -> Gen {
        self.state.gen
    }

    fn age(&self) -> VmTime {
        self.state.age()
    }

    fn lifespan(&self) -> VmTime {
        VmTime(self.state.config.lifespan_ns)
    }
}

// MessageHandler implementation
#[async_trait]
impl MessageHandler for BaseActor {
    fn handle_message<'a>(&'a mut self, message: Message) -> Pin<Box<dyn Future<Output = Vec<Message>> + Send + 'a>> {
        Box::pin(async move {
            // Validate message
            if let Err(e) = MessageProcessor::validate_message(&message, &self.actor_id) {
                return vec![MessageProcessor::create_response(
                    &self.actor_id,
                    &message.from,
                    Err(e)
                )];
            }

            // Record message reception
            self.record_state_change(
                format!("Received message from {:?}", message.from),
                serde_json::json!({
                    "sender": message.from,
                    "message_type": format!("{:?}", message.body)
                })
            );

            // Process message based on type
            match &message.body {
                MessageBody::Request { action, params } => {
                    self.handle_request(&message.from, action, params).await
                }
                MessageBody::Response { result: _ } => {
                    // Handle responses from other actors
                    println!("Actor {} received response from {}", self.actor_id, message.from);
                    vec![] // Typically no response to a response
                }
                MessageBody::Gossip(payload) => {
                    // Handle gossip message
                    println!("Actor {} received gossip from originator {}", self.actor_id, payload.originator);
                    // Here, an actor could store this info or decide to propagate it.
                    vec![]
                }
                MessageBody::DnaExchangeRequest => {
                    // Respond with a portion of our DNA
                    println!("Actor {} received DNA exchange request from {}", self.actor_id, message.from);
                    vec![Message {
                        from: self.actor_id.clone(),
                        to: message.from.clone(),
                        body: MessageBody::DnaExchangeResponse(self.get_actor_dna()),
                        timestamp: VmTime::now(),
                    }]
                }
                MessageBody::DnaExchangeResponse(fragments) => {
                    // Handle received DNA fragments
                    println!("Actor {} received {} DNA fragments from {}", self.actor_id, fragments.len(), message.from);
                    // Here, an actor could try to integrate the new DNA.
                    vec![]
                }
            }
        })
    }
}

// StateProvider implementation
#[async_trait]
impl StateProvider for BaseActor {
    fn get_current_state(&self) -> serde_json::Value {
        serde_json::json!({
            "actor_id": self.actor_id,
            "gen": self.state.gen.0,
            "age_ns": self.state.age().0,
            "lifespan_ns": self.state.config.lifespan_ns,
            "dna_fragments": self.dna.len(),
            "source_chain_entries": self.source_chain.len(),
            "is_alive": self.state.is_alive(),
            "last_activity": self.state.last_activity.0,
        })
    }

    fn get_actor_dna(&self) -> Vec<DnaFragment> {
        self.dna.clone()
    }
}

// DnaEvolver implementation
#[async_trait]
impl DnaEvolver for BaseActor {
    fn evolve_dna<'a>(&'a mut self, current_score: WellBecomingScore) -> Pin<Box<dyn Future<Output = Vec<Message>> + Send + 'a>> {
        Box::pin(async move {
            let mut evolved = false;
            let mut outgoing_messages = Vec::new();

            // Determine GNN service address from environment or fallback to default k8s service name
            let gnn_addr_str = self.gnn_service_addr.clone().unwrap_or_else(|| {
                std::env::var("GNN_SERVICE_ADDR").unwrap_or_else(|_| "gnn-service:8080".to_string())
            });

            // Integrate with GNN service for learning
            if let Ok(mut gnn_client) = GnnServiceClient::connect(&gnn_addr_str).await {
                // Generate teacher data for learning
                let pih_clone = self.pih.clone(); // Clone PIH to avoid borrow conflicts
                match self.generate_teacher_data(&pih_clone, current_score.0 as f32).await {
                    Ok(teacher_data) => {
                        // Send to GNN service for training
                        let train_msg = GnnServiceMessage::GenerateTeacherData {
                            actor_id: self.actor_id.clone(),
                            pih: self.pih.clone(),
                            current_phi: current_score.0 as f32,
                        };

                        if let Ok(GnnServiceResponse::TeacherDataGenerated { teacher_data: Some(td), .. }) =
                            gnn_client.send_message(&self.actor_id.0, &train_msg).await {

                            // Learn from teacher data
                            let _ = self.learn_from_teacher(&td).await;

                            // Predict Φ improvement
                            if let Some(phi_improvement) = self.predict_phi_improvement() {
                                if phi_improvement > 0.05 { // Significant improvement potential
                                    // Apply DPO rewriting
                                    let mut pih_copy = self.pih.clone();
                                    if let Ok(applied_rules) = self.apply_dpo_rewriting(&mut pih_copy, phi_improvement).await {
                                        if !applied_rules.is_empty() {
                                            self.pih = pih_copy;
                                            println!("Actor {}: Applied DPO rules: {:?}", self.actor_id, applied_rules);
                                            evolved = true;
                                        }
                                    }
                                }
                            }
                        }
                    }
                    Err(e) => eprintln!("Teacher data generation failed: {}", e),
                }
            }

            // Fallback to basic evolution if no GNN service available or no DPO applied
            if !evolved && current_score.0 < 0.5 {
                self.dna.push(DnaFragment("adaptation:improved_response".to_string()));
                self.record_state_change(
                    "DNA evolved for better adaptation".to_string(),
                    serde_json::json!({
                        "phi_score": current_score.0,
                        "new_dna_fragment": "adaptation:improved_response"
                    })
                );
                evolved = true;
            }

            if evolved {
                // If evolution occurred, create a gossip message to inform other actors.
                let gossip_payload = vm_types::GossipPayload {
                    originator: self.actor_id.clone(),
                    pih_summary: format!("PIH now has {} nodes after evolution.", self.pih.nodes.len()),
                    well_becoming_score: self.calculate_phi(),
                    ttl: 3, // Time-to-live for the gossip message
                };
                
                // Note: The recipient 'ActorId::broadcast()' is a conceptual placeholder.
                // The actual broadcast mechanism will be handled by the runtime.
                outgoing_messages.push(Message {
                    from: self.actor_id.clone(),
                    to: ActorId("broadcast".to_string()), // Placeholder for broadcast
                    body: MessageBody::Gossip(gossip_payload),
                    timestamp: VmTime::now(),
                });
            }

            outgoing_messages
        })
    }
}

// ResourceManager implementation
#[async_trait]
impl ResourceManager for BaseActor {
    fn consume_gen(&mut self, amount: Gen) -> bool {
        let success = self.state.consume_gen(amount);
        if success {
            self.record_state_change(
                format!("Consumed {} gen", amount.0),
                serde_json::json!({
                    "consumed_gen": amount.0,
                    "remaining_gen": self.state.gen.0
                })
            );
        }
        success
    }

    fn add_gen(&mut self, amount: Gen) {
        self.state.add_gen(amount);
        self.record_state_change(
            format!("Added {} gen", amount.0),
            serde_json::json!({
                "added_gen": amount.0,
                "total_gen": self.state.gen.0
            })
        );
    }
}

// LifecycleManager implementation
#[async_trait]
impl LifecycleManager for BaseActor {
    fn shutdown<'a>(&'a mut self) -> Pin<Box<dyn Future<Output = ()> + Send + 'a>> {
        Box::pin(async move {
            self.record_state_change(
                "Actor shutting down".to_string(),
                serde_json::json!({
                    "final_gen": self.state.gen.0,
                    "total_age_ns": self.state.age().0,
                    "source_chain_entries": self.source_chain.len()
                })
            );
            // Additional cleanup logic can be added here
        })
    }
}

// DataExchanger implementation
#[async_trait]
impl DataExchanger for BaseActor {
    fn handle_data_request<'a>(&'a mut self, requester: &'a ActorId, request_type: &'a str) -> Pin<Box<dyn Future<Output = Option<EncryptedData>> + Send + 'a>> {
        Box::pin(async move {
            match request_type {
                "phi_score" => {
                    let phi_score = self.calculate_phi();
                    let data = serde_json::to_vec(&phi_score).ok()?;
                    Some(self.encryption.encrypt(&data).ok()?)
                },
                "actor_state" => {
                    let state = self.get_current_state();
                    let data = serde_json::to_vec(&state).ok()?;
                    Some(self.encryption.encrypt(&data).ok()?)
                },
                _ => None,
            }
        })
    }

    fn process_encrypted_data<'a>(&'a mut self, sender: &'a ActorId, encrypted_data: &'a EncryptedData) -> Pin<Box<dyn Future<Output = Result<Vec<u8>, String>> + Send + 'a>> {
        Box::pin(async move {
            let decrypted_data = self.encryption.decrypt(encrypted_data)?;

            self.record_state_change(
                format!("Processed encrypted data from {:?}", sender),
                serde_json::json!({
                    "sender": sender,
                    "data_size": decrypted_data.len()
                })
            );

            Ok(decrypted_data)
        })
    }
}

// ChainProvider implementation
#[async_trait]
impl ChainProvider for BaseActor {
    fn source_chain(&self) -> &SourceChain {
        &self.source_chain
    }
}

// Composite AutopoieticActor implementation
// Liskov Substitution Principle: BaseActor can be used wherever AutopoieticActor is expected
impl AutopoieticActor for BaseActor {}

// LearningCapability implementation
#[async_trait]
impl LearningCapability for BaseActor {
    fn initialize_learning<'a>(&'a mut self) -> Pin<Box<dyn Future<Output = Result<(), String>> + Send + 'a>> {
        Box::pin(async move {
            // Initialize GNN service connection
            if let Some(ref addr) = self.gnn_service_addr {
                println!("Actor {}: Learning system initialized with GNN service at {}", self.actor_id, addr);
                Ok(())
            } else {
                Err("GNN service address not configured".to_string())
            }
        })
    }

    fn predict_phi_improvement(&self) -> Option<f32> {
        // This would connect to GNN service for prediction
        // For now, return a placeholder
        Some(0.1)
    }

    fn generate_teacher_data<'a>(&'a mut self, pih: &'a ProgramInteractionHypergraph, current_phi: f32) -> Pin<Box<dyn Future<Output = Result<TeacherData, String>> + Send + 'a>> {
        Box::pin(async move {
            // Generate teacher data based on PIH analysis
            let teacher_data = TeacherData {
                original_pih_summary: format!("PIH with {} nodes and {} edges", pih.nodes.len(), pih.edges.len()),
                identified_issues: vec![
                    "Potential optimization opportunities detected".to_string(),
                ],
                suggested_improvements: vec![
                    "Consider code restructuring for better performance".to_string(),
                ],
                predicted_phi_improvement: 0.15,
                confidence_score: 0.8,
                generated_code_suggestions: HashMap::new(),
            };

            Ok(teacher_data)
        })
    }

    fn learn_from_teacher<'a>(&'a mut self, teacher_data: &'a TeacherData) -> Pin<Box<dyn Future<Output = Result<(), String>> + Send + 'a>> {
        Box::pin(async move {
            // Incorporate teacher feedback into actor's knowledge
            println!("Actor {}: Learning from teacher data with confidence {:.2}",
                     self.actor_id, teacher_data.confidence_score);

            // Update internal state based on teacher data
            self.record_state_change(
                "Learned from teacher".to_string(),
                serde_json::json!({
                    "teacher_confidence": teacher_data.confidence_score,
                    "predicted_improvement": teacher_data.predicted_phi_improvement,
                    "issues_count": teacher_data.identified_issues.len()
                })
            );

            Ok(())
        })
    }

    fn apply_dpo_rewriting<'a>(&'a mut self, pih: &'a mut ProgramInteractionHypergraph, predicted_phi: f32) -> Pin<Box<dyn Future<Output = Result<Vec<String>, String>> + Send + 'a>> {
        Box::pin(async move {
            // Apply DPO rewriting based on Φ-score prediction
            if let Some(ref gnn_addr) = self.gnn_service_addr.clone() {
                if let Ok(mut gnn_client) = GnnServiceClient::connect(&gnn_addr).await {
                    let dpo_msg = GnnServiceMessage::ApplyDpoRewriting {
                        actor_id: self.actor_id.clone(),
                        pih: pih.clone(),
                        predicted_phi,
                    };

                    match gnn_client.send_message(&self.actor_id.0, &dpo_msg).await {
                        Ok(GnnServiceResponse::DpoRewritten { rewritten_pih: Some(new_pih), applied_rules, .. }) => {
                            *pih = new_pih;
                            Ok(applied_rules)
                        }
                        Ok(GnnServiceResponse::DpoRewritten { applied_rules, .. }) => {
                            Ok(applied_rules)
                        }
                        _ => Err("DPO rewriting failed".to_string()),
                    }
                } else {
                    Err("Failed to connect to GNN service".to_string())
                }
            } else {
                Err("GNN service address not configured".to_string())
            }
        })
    }
}

// Private methods
impl BaseActor {
    /// Handles incoming requests
    async fn handle_request(&mut self, sender: &ActorId, action: &str, params: &[u8]) -> Vec<Message> {
        match action {
            "get_state" => {
                let state = self.get_current_state();
                let data = serde_json::to_vec(&state).unwrap_or_default();
                vec![MessageProcessor::create_response(&self.actor_id, sender, Ok(data))]
            },
            "ping" => {
                vec![MessageProcessor::create_response(&self.actor_id, sender, Ok(b"pong".to_vec()))]
            },
            _ => {
                vec![MessageProcessor::create_response(
                    &self.actor_id,
                    sender,
                    Err(format!("Unknown action: {}", action))
                )]
            }
        }
    }
}
