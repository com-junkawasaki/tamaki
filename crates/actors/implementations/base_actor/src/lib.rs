//! # Base Actor Implementation
//!
//! This crate provides a basic implementation of the AutopoieticActor trait.
//! Following SOLID principles, it implements all required interfaces with
//! clear separation of concerns.

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::pin::Pin;
use std::future::Future;
use vm_types::{
    ActorId, Message, MessageBody, WellBecomingScore, DnaFragment, Gen,
    VmTime, EncryptedData
};
use vm_source_chain::SourceChain;
use actors_interfaces::*;
use actors_core::*;
use actors_gnn_service::{GnnServiceClient, GnnLearningCapability};
use actors_teacher_service::TeacherServiceClient;

/// Base actor implementation.
/// Open-Closed Principle: Extensible through composition
pub struct BaseActor {
    /// Actor identity
    actor_id: ActorId,
    /// Source chain for immutable history
    source_chain: SourceChain,
    /// Actor state
    state: ActorState,
    /// DNA fragments
    dna: Vec<DnaFragment>,
    /// Encryption manager
    encryption: EncryptionManager,
    /// GNN service client (external process)
    gnn_client: Option<GnnServiceClient>,
    /// Teacher service client (external process)
    teacher_client: Option<TeacherServiceClient>,
}

impl BaseActor {
    /// Creates a new base actor
    pub fn new(dna: Vec<DnaFragment>, config: ActorConfig) -> Result<Self, String> {
        let actor_id = ActorId::generate(); // Assuming ActorId has generate method
        let state = ActorState::new(config);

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
            dna,
            encryption,
            gnn_client: None,
            teacher_client: None,
        })
    }

    /// Connects to external GNN service
    pub async fn connect_gnn_service(&mut self, addr: &str) -> Result<(), String> {
        let client = GnnServiceClient::connect(addr).await?;
        self.gnn_client = Some(client);
        Ok(())
    }

    /// Connects to external teacher service
    pub async fn connect_teacher_service(&mut self, addr: &str) -> Result<(), String> {
        let client = TeacherServiceClient::connect(addr).await?;
        self.teacher_client = Some(client);
        Ok(())
    }

    /// Initializes learning with external services
    pub async fn initialize_external_learning(&mut self) -> Result<(), String> {
        if let Some(ref mut gnn_client) = self.gnn_client {
            let learning_capability = GnnLearningCapability::new(gnn_client, &self.actor_id.0);
            learning_capability.initialize_learning().await?;
        }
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
                MessageBody::Response { result } => {
                    // Handle responses from other actors
                    vec![MessageProcessor::create_response(
                        &self.actor_id,
                        &message.from,
                        Ok(b"Response acknowledged".to_vec())
                    )]
                }
                MessageBody::Gossip(_) |
                MessageBody::DnaExchangeRequest |
                MessageBody::DnaExchangeResponse(_) => {
                    // Placeholder for gossip and DNA exchange - not implemented yet
                    vec![MessageProcessor::create_response(
                        &self.actor_id,
                        &message.from,
                        Ok(b"Message type not implemented".to_vec())
                    )]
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
    fn evolve_dna<'a>(&'a mut self, current_score: WellBecomingScore) -> Pin<Box<dyn Future<Output = bool> + Send + 'a>> {
        Box::pin(async move {
            // Basic evolution logic - can be extended
            let evolved = if current_score.0 < 0.5 {
                // Add adaptation DNA fragment
                self.dna.push(DnaFragment("adaptation:improved_response".to_string()));
                self.record_state_change(
                    "DNA evolved for better adaptation".to_string(),
                    serde_json::json!({
                        "phi_score": current_score.0,
                        "new_dna_fragment": "adaptation:improved_response"
                    })
                );
                true
            } else {
                false
            };

            evolved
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
