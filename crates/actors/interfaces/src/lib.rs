//! # Actor Interfaces
//!
//! This crate defines the core interfaces that all actors must implement.
//! Following SOLID principles, interfaces are segregated by responsibility.
//!
//! ## Interface Segregation Principle
//! Each interface has a single, well-defined responsibility:
//! - `ActorIdentity` - Identity management
//! - `MessageHandler` - Message processing
//! - `StateProvider` - State management
//! - `DnaEvolver` - DNA evolution
//! - `ResourceManager` - Resource management
//! - `LifecycleManager` - Lifecycle management

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::pin::Pin;
use std::future::Future;
use vm_types::{
    ActorId, Message, MessageBody, WellBecomingScore, DnaFragment, Gen,
    VmTime, EncryptedData
};
use vm_source_chain::SourceChain;
use vm_gnn::{ProgramInteractionHypergraph, TeacherData};

/// Core actor identity interface.
/// Single Responsibility: Identity management
#[async_trait]
pub trait ActorIdentity {
    /// Returns the unique identifier for this actor
    fn actor_id(&self) -> &ActorId;

    /// Returns the actor's current generation number
    fn get_gen(&self) -> Gen;

    /// Returns the actor's age in nanoseconds
    fn age(&self) -> VmTime;

    /// Returns the actor's lifespan in nanoseconds
    fn lifespan(&self) -> VmTime;
}

/// Message handling interface.
/// Single Responsibility: Message processing and communication
#[async_trait]
pub trait MessageHandler {
    /// Processes an incoming message and returns outgoing messages
    fn handle_message<'a>(&'a mut self, message: Message) -> Pin<Box<dyn Future<Output = Vec<Message>> + Send + 'a>>;
}

/// State management interface.
/// Single Responsibility: State provision and management
#[async_trait]
pub trait StateProvider {
    /// Returns the current internal state as JSON
    fn get_current_state(&self) -> serde_json::Value;

    /// Returns the actor's DNA fragments
    fn get_actor_dna(&self) -> Vec<DnaFragment>;
}

/// DNA evolution interface.
/// Single Responsibility: DNA evolution logic
#[async_trait]
pub trait DnaEvolver {
    /// Attempts to evolve the actor's DNA based on experience and Φ feedback.
    /// Returns a list of messages to be sent, e.g., gossip about the evolution.
    fn evolve_dna<'a>(&'a mut self, current_score: WellBecomingScore) -> Pin<Box<dyn Future<Output = Vec<Message>> + Send + 'a>>;
}

/// Resource management interface.
/// Single Responsibility: Resource allocation and management
#[async_trait]
pub trait ResourceManager {
    /// Consumes generation energy, returns success
    fn consume_gen(&mut self, amount: Gen) -> bool;

    /// Adds generation energy to reserves
    fn add_gen(&mut self, amount: Gen);
}

/// Lifecycle management interface.
/// Single Responsibility: Actor lifecycle operations
#[async_trait]
pub trait LifecycleManager {
    /// Gracefully shuts down the actor
    fn shutdown<'a>(&'a mut self) -> Pin<Box<dyn Future<Output = ()> + Send + 'a>>;
}

/// Data exchange interface.
/// Single Responsibility: Secure data exchange between actors
#[async_trait]
pub trait DataExchanger {
    /// Handles data requests from other actors
    fn handle_data_request<'a>(&'a mut self, requester: &'a ActorId, request_type: &'a str) -> Pin<Box<dyn Future<Output = Option<EncryptedData>> + Send + 'a>>;

    /// Processes encrypted data from other actors
    fn process_encrypted_data<'a>(&'a mut self, sender: &'a ActorId, encrypted_data: &'a EncryptedData) -> Pin<Box<dyn Future<Output = Result<Vec<u8>, String>> + Send + 'a>>;
}

/// Source chain interface.
/// Single Responsibility: Immutable history management
#[async_trait]
pub trait ChainProvider {
    /// Returns a reference to the actor's source chain
    fn source_chain(&self) -> &SourceChain;
}

/// Composite interface that combines all actor capabilities.
/// Dependency Inversion Principle: High-level modules depend on abstractions
#[async_trait]
pub trait AutopoieticActor: Send + Sync +
    ActorIdentity +
    MessageHandler +
    StateProvider +
    DnaEvolver +
    ResourceManager +
    LifecycleManager +
    DataExchanger +
    ChainProvider
{
    // Marker trait - implementations must satisfy all the above traits
    // This ensures Liskov Substitution Principle compliance
}

/// Learning capability interface.
/// Single Responsibility: Self-learning and adaptation
#[async_trait]
pub trait LearningCapability {
    /// Initializes the learning system
    fn initialize_learning<'a>(&'a mut self) -> Pin<Box<dyn Future<Output = Result<(), String>> + Send + 'a>>;

    /// Predicts Φ-score improvement for current state
    fn predict_phi_improvement(&self) -> Option<f32>;

    /// Generates teacher data for learning
    fn generate_teacher_data<'a>(&'a mut self, pih: &'a ProgramInteractionHypergraph, current_phi: f32) -> Pin<Box<dyn Future<Output = Result<TeacherData, String>> + Send + 'a>>;

    /// Learns from teacher feedback
    fn learn_from_teacher<'a>(&'a mut self, teacher_data: &'a TeacherData) -> Pin<Box<dyn Future<Output = Result<(), String>> + Send + 'a>>;

    /// Applies DPO rewriting based on Φ-score prediction
    fn apply_dpo_rewriting<'a>(&'a mut self, pih: &'a mut ProgramInteractionHypergraph, predicted_phi: f32) -> Pin<Box<dyn Future<Output = Result<Vec<String>, String>> + Send + 'a>>;
}

/// Actor factory interface.
/// Dependency Inversion Principle: Creation depends on abstraction
#[async_trait]
pub trait ActorFactory {
    /// Creates a new actor instance
    async fn create_actor(&self, dna: Vec<DnaFragment>) -> Result<Box<dyn AutopoieticActor>, String>;
}

/// Actor registry interface.
/// Single Responsibility: Actor discovery and management
#[async_trait]
pub trait ActorRegistry {
    /// Registers an actor
    async fn register_actor(&mut self, actor: Box<dyn AutopoieticActor>) -> Result<(), String>;

    /// Finds an actor by ID
    async fn find_actor(&self, actor_id: &ActorId) -> Option<&dyn AutopoieticActor>;

    /// Lists all registered actors
    async fn list_actors(&self) -> Vec<&dyn AutopoieticActor>;
}
