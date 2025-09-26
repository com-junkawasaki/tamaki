//! # Actor Core Components
//!
//! This crate provides core components and utilities for actor implementations.
//! Following SOLID principles, it contains only essential shared functionality.

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use vm_types::{
    ActorId, Message, MessageBody, WellBecomingScore, DnaFragment, Gen, Energy,
    VmTime, EncryptedData, ActorEncryptionKey
};
use vm_source_chain::SourceChain;
use actors_interfaces::*;

/// Actor configuration structure.
/// Single Responsibility: Configuration management
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActorConfig {
    /// Maximum generation energy
    pub max_gen: u128,
    /// Initial generation energy
    pub initial_gen: u128,
    /// Actor lifespan in nanoseconds
    pub lifespan_ns: u128,
    /// Learning rate for adaptation
    pub learning_rate: f64,
}

/// Default actor configuration
impl Default for ActorConfig {
    fn default() -> Self {
        Self {
            max_gen: 1000,
            initial_gen: 100,
            lifespan_ns: 365 * 24 * 60 * 60 * 1_000_000_000, // 1 year in nanoseconds
            learning_rate: 0.001,
        }
    }
}

/// Actor state structure.
/// Single Responsibility: State encapsulation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActorState {
    /// Current generation level
    pub gen: Gen,
    /// Actor configuration
    pub config: ActorConfig,
    /// Creation timestamp
    pub birth_time: VmTime,
    /// Last activity timestamp
    pub last_activity: VmTime,
    /// Performance metrics
    pub metrics: HashMap<String, f64>,
}

impl ActorState {
    /// Creates a new actor state
    pub fn new(config: ActorConfig) -> Self {
        let now = VmTime::now();
        Self {
            gen: Gen(config.initial_gen),
            config,
            birth_time: now,
            last_activity: now,
            metrics: HashMap::new(),
        }
    }

    /// Updates the last activity timestamp
    pub fn update_activity(&mut self) {
        self.last_activity = VmTime::now();
    }

    /// Checks if the actor can consume the specified amount of gen
    pub fn can_consume_gen(&self, amount: Gen) -> bool {
        self.gen.0 >= amount.0
    }

    /// Consumes gen, returns success
    pub fn consume_gen(&mut self, amount: Gen) -> bool {
        if self.can_consume_gen(amount) {
            self.gen.0 -= amount.0;
            true
        } else {
            false
        }
    }

    /// Adds gen to reserves (with cap)
    pub fn add_gen(&mut self, amount: Gen) {
        self.gen.0 = (self.gen.0 + amount.0).min(self.config.max_gen);
    }

    /// Calculates current age
    pub fn age(&self) -> VmTime {
        VmTime(VmTime::now().0 - self.birth_time.0)
    }

    /// Checks if actor is still alive
    pub fn is_alive(&self) -> bool {
        self.age().0 < self.config.lifespan_ns
    }
}

/// Message processing utilities.
/// Single Responsibility: Message routing and validation
pub struct MessageProcessor;

impl MessageProcessor {
    /// Validates a message for this actor
    pub fn validate_message(message: &Message, actor_id: &ActorId) -> Result<(), String> {
        if &message.to != actor_id {
            return Err("Message not addressed to this actor".to_string());
        }
        Ok(())
    }

    /// Creates a response message
    pub fn create_response(from: &ActorId, to: &ActorId, result: Result<Vec<u8>, String>) -> Message {
        let body = match result {
            Ok(data) => MessageBody::Response {
                result: Ok(data),
            },
            Err(error) => MessageBody::Response {
                result: Err(error),
            },
        };

        Message {
            from: from.clone(),
            to: to.clone(),
            body,
        }
    }
}

/// Encryption utilities.
/// Single Responsibility: Data encryption/decryption
pub struct EncryptionManager {
    key: ActorEncryptionKey,
}

impl EncryptionManager {
    /// Creates a new encryption manager
    pub fn new(actor_id: &ActorId) -> Self {
        Self {
            key: ActorEncryptionKey::from_actor_id(actor_id),
        }
    }

    /// Encrypts data
    pub fn encrypt(&self, data: &[u8]) -> Result<EncryptedData, String> {
        self.key.encrypt(data)
    }

    /// Decrypts data
    pub fn decrypt(&self, encrypted_data: &EncryptedData) -> Result<Vec<u8>, String> {
        self.key.decrypt(encrypted_data)
    }
}

/// Actor registry implementation.
/// Single Responsibility: Actor discovery and management
pub struct ActorRegistryImpl {
    actors: RwLock<HashMap<ActorId, Box<dyn AutopoieticActor>>>,
}

impl ActorRegistryImpl {
    /// Creates a new actor registry
    pub fn new() -> Self {
        Self {
            actors: RwLock::new(HashMap::new()),
        }
    }
}

#[async_trait]
impl ActorRegistry for ActorRegistryImpl {
    async fn register_actor(&mut self, actor: Box<dyn AutopoieticActor>) -> Result<(), String> {
        let actor_id = actor.actor_id().clone();
        let mut actors = self.actors.write().await;

        if actors.contains_key(&actor_id) {
            return Err(format!("Actor {} already registered", actor_id));
        }

        actors.insert(actor_id, actor);
        Ok(())
    }

    async fn find_actor(&self, actor_id: &ActorId) -> Option<&dyn AutopoieticActor> {
        // Note: This implementation is simplified. In a real system,
        // you'd need to handle the lifetime issues differently.
        // For now, we return None as this is a placeholder.
        None
    }

    async fn list_actors(&self) -> Vec<&dyn AutopoieticActor> {
        // Note: This implementation is simplified. In a real system,
        // you'd need to handle the lifetime issues differently.
        // For now, we return an empty vector as this is a placeholder.
        Vec::new()
    }
}

/// Thread-safe actor registry
pub type SharedActorRegistry = Arc<ActorRegistryImpl>;

/// Creates a new shared actor registry
pub fn create_actor_registry() -> SharedActorRegistry {
    Arc::new(ActorRegistryImpl::new())
}

/// Utility functions for actor lifecycle management
pub mod lifecycle {
    use super::*;

    /// Checks if an actor should be terminated based on its state
    pub fn should_terminate(state: &ActorState) -> bool {
        !state.is_alive() || state.gen.0 == 0
    }

    /// Calculates Φ-score based on actor state
    pub fn calculate_phi_score(state: &ActorState) -> WellBecomingScore {
        let age_factor = (state.age().0 as f64 / state.config.lifespan_ns as f64).min(1.0);
        let gen_factor = state.gen.0 as f64 / state.config.max_gen as f64;

        // Simple Φ calculation - can be extended with more complex logic
        let phi = (age_factor * 0.3 + gen_factor * 0.7).min(1.0);
        WellBecomingScore(phi)
    }
}

/// Performance monitoring utilities
pub mod monitoring {
    use super::*;

    /// Actor performance metrics
    #[derive(Debug, Clone, Serialize, Deserialize)]
    pub struct ActorMetrics {
        pub messages_processed: u64,
        pub average_response_time: f64,
        pub error_rate: f64,
        pub phi_score_history: Vec<f64>,
    }

    impl Default for ActorMetrics {
        fn default() -> Self {
            Self {
                messages_processed: 0,
                average_response_time: 0.0,
                error_rate: 0.0,
                phi_score_history: Vec::new(),
            }
        }
    }

    impl ActorMetrics {
        /// Records a message processing event
        pub fn record_message(&mut self, response_time_ms: f64, success: bool) {
            self.messages_processed += 1;

            // Update average response time
            let alpha = 0.1; // Exponential moving average factor
            self.average_response_time = self.average_response_time * (1.0 - alpha) + response_time_ms * alpha;

            // Update error rate
            let current_error_rate = if success { 0.0 } else { 1.0 };
            self.error_rate = self.error_rate * (1.0 - alpha) + current_error_rate * alpha;
        }

        /// Records a Φ-score measurement
        pub fn record_phi_score(&mut self, phi_score: f64) {
            self.phi_score_history.push(phi_score);

            // Keep only last 100 measurements
            if self.phi_score_history.len() > 100 {
                self.phi_score_history.remove(0);
            }
        }

        /// Gets the average Φ-score over recent history
        pub fn average_phi_score(&self) -> Option<f64> {
            if self.phi_score_history.is_empty() {
                None
            } else {
                Some(self.phi_score_history.iter().sum::<f64>() / self.phi_score_history.len() as f64)
            }
        }
    }
}
