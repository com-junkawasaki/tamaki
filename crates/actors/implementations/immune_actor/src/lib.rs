//! # Immune Actor Implementation
//!
//! This actor specializes in system health monitoring and intervention.
//! Following SOLID principles, it composes BaseActor and adds immune-specific capabilities.

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::pin::Pin;
use std::future::Future;
use std::sync::Arc;
use tokio::sync::RwLock;
use vm_types::{
    ActorId, Message, MessageBody, WellBecomingScore, DnaFragment, Gen,
    VmTime, EncryptedData
};
use vm_source_chain::SourceChain;
use actors_interfaces::*;
use actors_core::*;
use actors_base_actor::BaseActor;

/// Immune system specific configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImmuneConfig {
    /// Threshold for intervention (0.0 to 1.0)
    pub intervention_threshold: f64,
    /// Monitoring interval in nanoseconds
    pub monitoring_interval_ns: u128,
    /// Maximum interventions per monitoring cycle
    pub max_interventions_per_cycle: usize,
}

impl Default for ImmuneConfig {
    fn default() -> Self {
        Self {
            intervention_threshold: 0.7,
            monitoring_interval_ns: 60 * 1_000_000_000, // 1 minute
            max_interventions_per_cycle: 5,
        }
    }
}

/// Intervention record
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Intervention {
    pub timestamp: VmTime,
    pub target_actor: ActorId,
    pub intervention_type: String,
    pub phi_before: f64,
    pub phi_after: f64,
    pub success: bool,
}

/// Immune Actor implementation.
/// Single Responsibility: System health monitoring and intervention
/// Open-Closed Principle: Extensible through composition
pub struct ImmuneActor {
    /// Base actor functionality (composition over inheritance)
    base: BaseActor,
    /// Immune-specific configuration
    immune_config: ImmuneConfig,
    /// Actor monitoring data
    actor_scores: Arc<RwLock<HashMap<ActorId, WellBecomingScore>>>,
    /// Intervention history
    intervention_history: Arc<RwLock<Vec<Intervention>>>,
    /// Last monitoring timestamp
    last_monitoring: VmTime,
}

impl ImmuneActor {
    /// Creates a new immune actor
    pub fn new(dna: Vec<DnaFragment>, base_config: ActorConfig, immune_config: ImmuneConfig) -> Result<Self, String> {
        let base = BaseActor::new(dna, base_config)?;
        let now = VmTime::now();

        Ok(Self {
            base,
            immune_config,
            actor_scores: Arc::new(RwLock::new(HashMap::new())),
            intervention_history: Arc::new(RwLock::new(Vec::new())),
            last_monitoring: now,
        })
    }

    /// Records monitoring data for an actor
    async fn record_actor_score(&self, actor_id: &ActorId, score: WellBecomingScore) {
        let mut scores = self.actor_scores.write().await;
        scores.insert(actor_id.clone(), score);
    }

    /// Gets all actor scores
    async fn get_all_actor_scores(&self) -> HashMap<ActorId, WellBecomingScore> {
        let scores = self.actor_scores.read().await;
        scores.clone()
    }

    /// Records an intervention
    async fn record_intervention(&self, intervention: Intervention) {
        let mut history = self.intervention_history.write().await;
        history.push(intervention);

        // Keep only last 100 interventions
        if history.len() > 100 {
            history.remove(0);
        }
    }

    /// Performs health monitoring and interventions
    async fn perform_monitoring(&mut self) -> Vec<Message> {
        let mut messages = Vec::new();
        let now = VmTime::now();

        // Check if it's time for monitoring
        if now.0 - self.last_monitoring.0 < self.immune_config.monitoring_interval_ns {
            return messages;
        }

        self.last_monitoring = now;
        let scores = self.get_all_actor_scores().await;

        // Identify actors needing intervention
        let mut interventions_needed = Vec::new();
        for (actor_id, score) in scores.iter() {
            if score.0 < self.immune_config.intervention_threshold {
                interventions_needed.push(actor_id.clone());
            }
        }

        // Limit interventions per cycle
        let max_interventions = self.immune_config.max_interventions_per_cycle.min(interventions_needed.len());

        for actor_id in interventions_needed.into_iter().take(max_interventions) {
            if let Some(score) = scores.get(&actor_id) {
                // Create intervention message
                let intervention_msg = Message {
                    from: self.base.actor_id().clone(),
                    to: actor_id.clone(),
                    body: MessageBody::Request {
                        action: "immune_intervention".to_string(),
                        params: serde_json::to_vec(&serde_json::json!({
                            "intervention_type": "health_boost",
                            "current_phi": score.0,
                            "threshold": self.immune_config.intervention_threshold
                        })).unwrap_or_default(),
                    },
                };
                messages.push(intervention_msg);
            }
        }

        messages
    }
}

// Delegate all interface implementations to base actor
// Composition pattern - ImmuneActor IS-A AutopoieticActor through delegation

impl ActorIdentity for ImmuneActor {
    fn actor_id(&self) -> &ActorId {
        self.base.actor_id()
    }

    fn get_gen(&self) -> Gen {
        self.base.get_gen()
    }

    fn age(&self) -> VmTime {
        self.base.age()
    }

    fn lifespan(&self) -> VmTime {
        self.base.lifespan()
    }
}

impl StateProvider for ImmuneActor {
    fn get_current_state(&self) -> serde_json::Value {
        let base_state = self.base.get_current_state();
        let mut state = base_state.as_object().unwrap_or(&serde_json::Map::new()).clone();

        // Add immune-specific state
        state.insert("intervention_threshold".to_string(), self.immune_config.intervention_threshold.into());
        state.insert("monitoring_interval_ns".to_string(), self.immune_config.monitoring_interval_ns.into());
        state.insert("max_interventions_per_cycle".to_string(), self.immune_config.max_interventions_per_cycle.into());

        serde_json::Value::Object(state)
    }

    fn get_actor_dna(&self) -> Vec<DnaFragment> {
        self.base.get_actor_dna()
    }
}

impl ResourceManager for ImmuneActor {
    fn consume_gen(&mut self, amount: Gen) -> bool {
        self.base.consume_gen(amount)
    }

    fn add_gen(&mut self, amount: Gen) {
        self.base.add_gen(amount)
    }
}

impl ChainProvider for ImmuneActor {
    fn source_chain(&self) -> &SourceChain {
        self.base.source_chain()
    }
}

// Enhanced implementations for immune-specific behavior

impl MessageHandler for ImmuneActor {
    fn handle_message<'a>(&'a mut self, message: Message) -> Pin<Box<dyn Future<Output = Vec<Message>> + Send + 'a>> {
        Box::pin(async move {
            // Handle immune-specific messages first
            match &message.body {
                MessageBody::Request { action, params } => {
                    match action.as_str() {
                        "monitor" => {
                            return self.handle_monitor_request(&message.from).await;
                        }
                        "adjust_threshold" => {
                            return self.handle_threshold_adjustment(&message.from, params).await;
                        }
                        "report_phi" => {
                            return self.handle_phi_report(&message.from, params).await;
                        }
                        _ => {}
                    }
                }
                _ => {}
            }

            // Delegate to base actor for other messages
            self.base.handle_message(message).await
        })
    }
}

impl DnaEvolver for ImmuneActor {
    fn evolve_dna<'a>(&'a mut self, current_score: WellBecomingScore) -> Pin<Box<dyn Future<Output = bool> + Send + 'a>> {
        Box::pin(async move {
            // Immune-specific evolution logic
            let intervention_success_rate = self.calculate_intervention_success_rate().await;

            let evolved = if intervention_success_rate < 0.6 {
                // Evolve for better intervention strategies
                self.base.get_actor_dna().push(DnaFragment("immune:evolution:better_interventions".to_string()));
                true
            } else {
                // Delegate to base evolution
                self.base.evolve_dna(current_score).await
            };

            evolved
        })
    }
}

impl LifecycleManager for ImmuneActor {
    fn shutdown<'a>(&'a mut self) -> Pin<Box<dyn Future<Output = ()> + Send + 'a>> {
        Box::pin(async move {
            // Immune-specific shutdown logic
            let final_stats = serde_json::json!({
                "total_interventions": self.intervention_history.read().await.len(),
                "intervention_success_rate": self.calculate_intervention_success_rate().await,
                "monitored_actors": self.actor_scores.read().await.len()
            });

            // Record final immune stats
            self.base.record_state_change(
                "Immune system shutdown".to_string(),
                final_stats
            );

            // Delegate to base shutdown
            self.base.shutdown().await;
        })
    }
}

impl DataExchanger for ImmuneActor {
    fn handle_data_request<'a>(&'a mut self, requester: &'a ActorId, request_type: &'a str) -> Pin<Box<dyn Future<Output = Option<EncryptedData>> + Send + 'a>> {
        Box::pin(async move {
            match request_type {
                "immune_stats" => {
                    let stats = self.get_immune_stats().await;
                    let data = serde_json::to_vec(&stats).ok()?;
                    Some(self.base.encryption.encrypt(&data).ok()?)
                }
                _ => {
                    // Delegate to base for other requests
                    self.base.handle_data_request(requester, request_type).await
                }
            }
        })
    }

    fn process_encrypted_data<'a>(&'a mut self, sender: &'a ActorId, encrypted_data: &'a EncryptedData) -> Pin<Box<dyn Future<Output = Result<Vec<u8>, String>> + Send + 'a>> {
        self.base.process_encrypted_data(sender, encrypted_data)
    }
}

// Composite AutopoieticActor implementation
impl AutopoieticActor for ImmuneActor {}

// Immune-specific methods
impl ImmuneActor {
    /// Handles monitoring requests
    async fn handle_monitor_request(&self, requester: &ActorId) -> Vec<Message> {
        let scores = self.get_all_actor_scores().await;
        let history = self.intervention_history.read().await;

        let response_data = serde_json::json!({
            "monitored_actors": scores.len(),
            "intervention_threshold": self.immune_config.intervention_threshold,
            "recent_interventions": history.len(),
            "actor_scores": scores.into_iter().map(|(id, score)| (id.0, score.0)).collect::<HashMap<_, _>>()
        });

        vec![MessageProcessor::create_response(
            &self.base.actor_id,
            requester,
            serde_json::to_vec(&response_data)
        )]
    }

    /// Handles threshold adjustment requests
    async fn handle_threshold_adjustment(&mut self, requester: &ActorId, params: &[u8]) -> Vec<Message> {
        match serde_json::from_slice::<f64>(params) {
            Ok(threshold) => {
                self.immune_config.intervention_threshold = threshold.clamp(0.0, 1.0);
                vec![MessageProcessor::create_response(
                    &self.base.actor_id,
                    requester,
                    Ok(b"Threshold adjusted".to_vec())
                )]
            }
            Err(_) => {
                vec![MessageProcessor::create_response(
                    &self.base.actor_id,
                    requester,
                    Err("Invalid threshold value".to_string())
                )]
            }
        }
    }

    /// Handles Φ-score reports from other actors
    async fn handle_phi_report(&mut self, reporter: &ActorId, params: &[u8]) -> Vec<Message> {
        match serde_json::from_slice::<f64>(params) {
            Ok(phi_score) => {
                let score = WellBecomingScore(phi_score.clamp(0.0, 1.0));
                self.record_actor_score(reporter, score).await;

                vec![MessageProcessor::create_response(
                    &self.base.actor_id,
                    reporter,
                    Ok(b"Φ-score recorded".to_vec())
                )]
            }
            Err(_) => {
                vec![MessageProcessor::create_response(
                    &self.base.actor_id,
                    reporter,
                    Err("Invalid Φ-score value".to_string())
                )]
            }
        }
    }

    /// Calculates intervention success rate
    async fn calculate_intervention_success_rate(&self) -> f64 {
        let history = self.intervention_history.read().await;
        if history.is_empty() {
            return 1.0; // No interventions, assume perfect
        }

        let successful = history.iter().filter(|i| i.success).count();
        successful as f64 / history.len() as f64
    }

    /// Gets comprehensive immune system statistics
    async fn get_immune_stats(&self) -> serde_json::Value {
        let scores = self.get_all_actor_scores().await;
        let history = self.intervention_history.read().await;
        let success_rate = self.calculate_intervention_success_rate().await;

        serde_json::json!({
            "config": self.immune_config,
            "monitored_actors": scores.len(),
            "total_interventions": history.len(),
            "intervention_success_rate": success_rate,
            "recent_scores": scores.into_iter().take(10).map(|(id, score)| (id.0, score.0)).collect::<HashMap<_, _>>(),
            "last_monitoring": self.last_monitoring.0
        })
    }

    /// Performs periodic monitoring (called by external scheduler)
    pub async fn perform_monitoring_cycle(&mut self) -> Vec<Message> {
        self.perform_monitoring().await
    }
}
