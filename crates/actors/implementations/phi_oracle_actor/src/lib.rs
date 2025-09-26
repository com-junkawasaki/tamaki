//! # Phi Oracle Actor Implementation
//!
//! This actor specializes in monitoring and calculating global Φ-scores.
//! Following SOLID principles, it composes BaseActor and adds oracle-specific capabilities.

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::pin::Pin;
use std::future::Future;
use std::sync::Arc;
use tokio::sync::RwLock;
use vm_types::{
    ActorId, Message, MessageBody, WellBecomingScore, DnaFragment, Gen,
    VmTime, EncryptedData, GossipPayload
};
use vm_source_chain::SourceChain;
use actors_interfaces::*;
use actors_core::*;

/// Phi oracle specific configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PhiOracleConfig {
    /// Global Φ-score calculation interval in nanoseconds
    pub calculation_interval_ns: u128,
    /// Minimum actors required for global calculation
    pub min_actors_for_global_calc: usize,
    /// Φ-score decay factor for inactive actors
    pub inactive_decay_factor: f64,
    /// Maximum history size for Φ-score tracking
    pub max_history_size: usize,
}

impl Default for PhiOracleConfig {
    fn default() -> Self {
        Self {
            calculation_interval_ns: 300 * 1_000_000_000, // 5 minutes
            min_actors_for_global_calc: 3,
            inactive_decay_factor: 0.95,
            max_history_size: 1000,
        }
    }
}

/// Global Φ-score metrics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GlobalPhiMetrics {
    pub global_phi_score: f64,
    pub active_actors: usize,
    pub total_actors: usize,
    pub average_phi_score: f64,
    pub phi_score_variance: f64,
    pub last_calculation: VmTime,
    pub phi_history: Vec<f64>,
}

impl GlobalPhiMetrics {
    fn new() -> Self {
        Self {
            global_phi_score: 0.0,
            active_actors: 0,
            total_actors: 0,
            average_phi_score: 0.0,
            phi_score_variance: 0.0,
            last_calculation: VmTime::now(),
            phi_history: Vec::new(),
        }
    }

    fn update(&mut self, actor_scores: &HashMap<ActorId, WellBecomingScore>) {
        self.total_actors = actor_scores.len();
        self.active_actors = actor_scores.values().filter(|&score| score.0 > 0.1).count();

        if actor_scores.is_empty() {
            self.global_phi_score = 0.0;
            self.average_phi_score = 0.0;
            self.phi_score_variance = 0.0;
        } else {
            let scores: Vec<f64> = actor_scores.values().map(|s| s.0).collect();
            self.average_phi_score = scores.iter().sum::<f64>() / scores.len() as f64;

            // Calculate variance
            let variance = scores.iter()
                .map(|score| (score - self.average_phi_score).powi(2))
                .sum::<f64>() / scores.len() as f64;
            self.phi_score_variance = variance.sqrt();

            // Global Φ-score is harmonic mean of individual scores with bonuses
            let harmonic_sum: f64 = scores.iter().map(|&s| 1.0 / (s + 0.1)).sum();
            let harmonic_mean = scores.len() as f64 / harmonic_sum;

            // Bonuses for system health indicators
            let activity_bonus = (self.active_actors as f64 / self.total_actors as f64).min(1.0) * 0.1;
            let diversity_bonus = (1.0 - self.phi_score_variance.min(1.0)) * 0.1;

            self.global_phi_score = (harmonic_mean + activity_bonus + diversity_bonus).min(1.0);
        }

        self.last_calculation = VmTime::now();

        // Maintain history
        self.phi_history.push(self.global_phi_score);
        if self.phi_history.len() > 1000 { // Keep last 1000 entries
            self.phi_history.remove(0);
        }
    }
}

/// Phi Oracle Actor implementation.
/// Single Responsibility: Global Φ-score monitoring and calculation
/// Open-Closed Principle: Extensible through composition
pub struct PhiOracleActor {
    /// Base actor functionality (composition over inheritance)
    base: BaseActor,
    /// Phi oracle-specific configuration
    oracle_config: PhiOracleConfig,
    /// Global Φ-score metrics
    global_metrics: Arc<RwLock<GlobalPhiMetrics>>,
    /// Actor Φ-scores collected from the system
    actor_scores: Arc<RwLock<HashMap<ActorId, WellBecomingScore>>>,
    /// Last global calculation timestamp
    last_calculation: VmTime,
    /// Global actor metrics collected from other actors
    global_actor_metrics: RwLock<HashMap<ActorId, GossipPayload>>,
}

impl PhiOracleActor {
    /// Creates a new phi oracle actor
    pub fn new(dna: Vec<DnaFragment>, base_config: ActorConfig, oracle_config: PhiOracleConfig) -> Result<Self, String> {
        let base = BaseActor::new(dna, base_config)?;
        let now = VmTime::now();

        Ok(Self {
            base,
            oracle_config,
            global_metrics: Arc::new(RwLock::new(GlobalPhiMetrics::new())),
            actor_scores: Arc::new(RwLock::new(HashMap::new())),
            last_calculation: now,
            global_actor_metrics: RwLock::new(HashMap::new()),
        })
    }

    /// Records Φ-score from an actor
    async fn record_actor_phi(&self, actor_id: &ActorId, phi_score: WellBecomingScore) {
        let mut scores = self.actor_scores.write().await;
        scores.insert(actor_id.clone(), phi_score);
    }

    /// Gets all actor Φ-scores
    async fn get_all_actor_scores(&self) -> HashMap<ActorId, WellBecomingScore> {
        let scores = self.actor_scores.read().await;
        scores.clone()
    }

    /// Calculates and updates global Φ-score
    async fn calculate_global_phi(&mut self) -> WellBecomingScore {
        let scores = self.get_all_actor_scores().await;
        let mut metrics = self.global_metrics.write().await;

        // Apply decay to inactive actors
        let decayed_scores: HashMap<ActorId, WellBecomingScore> = scores.into_iter()
            .map(|(id, score)| {
                // Simple decay logic - could be more sophisticated
                let decayed_score = score.0 * self.oracle_config.inactive_decay_factor;
                (id, WellBecomingScore(decayed_score))
            })
            .collect();

        metrics.update(&decayed_scores);
        self.last_calculation = VmTime::now();

        WellBecomingScore(metrics.global_phi_score)
    }

    /// Performs periodic global Φ-score calculation
    async fn perform_global_calculation(&mut self) -> Vec<Message> {
        let now = VmTime::now();

        // Check if it's time for global calculation
        if now.0 - self.last_calculation.0 < self.oracle_config.calculation_interval_ns {
            return Vec::new();
        }

        let global_phi = self.calculate_global_phi().await;

        // Record in source chain
        self.base.record_state_change(
            "Global Φ-score calculated".to_string(),
            serde_json::json!({
                "global_phi": global_phi.0,
                "calculation_time": now.0,
                "active_actors": self.global_metrics.read().await.active_actors
            })
        );

        // Return monitoring message (could be used by other actors)
        vec![Message {
            from: self.base.actor_id().clone(),
            to: self.base.actor_id().clone(), // Self-message for logging
            body: MessageBody::Request {
                action: "global_phi_update".to_string(),
                params: serde_json::to_vec(&global_phi).unwrap_or_default(),
            },
        }]
    }
}

// Delegate all interface implementations to base actor
// Composition pattern - PhiOracleActor IS-A AutopoieticActor through delegation

impl ActorIdentity for PhiOracleActor {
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

impl StateProvider for PhiOracleActor {
    fn get_current_state(&self) -> serde_json::Value {
        let base_state = self.base.get_current_state();
        let mut state = base_state.as_object().unwrap_or(&serde_json::Map::new()).clone();

        // Add oracle-specific state
        state.insert("oracle_config".to_string(), serde_json::to_value(&self.oracle_config).unwrap());
        state.insert("calculation_interval_ns".to_string(), self.oracle_config.calculation_interval_ns.into());
        state.insert("min_actors_for_global_calc".to_string(), self.oracle_config.min_actors_for_global_calc.into());

        serde_json::Value::Object(state)
    }

    fn get_actor_dna(&self) -> Vec<DnaFragment> {
        self.base.get_actor_dna()
    }
}

impl ResourceManager for PhiOracleActor {
    fn consume_gen(&mut self, amount: Gen) -> bool {
        self.base.consume_gen(amount)
    }

    fn add_gen(&mut self, amount: Gen) {
        self.base.add_gen(amount)
    }
}

impl ChainProvider for PhiOracleActor {
    fn source_chain(&self) -> &SourceChain {
        self.base.source_chain()
    }
}

// Enhanced implementations for oracle-specific behavior

#[async_trait]
impl MessageHandler for PhiOracleActor {
    fn handle_message<'a>(&'a mut self, message: Message) -> Pin<Box<dyn Future<Output = Vec<Message>> + Send + 'a>> {
        Box::pin(async move {
            // Handle oracle-specific messages first
            match &message.body {
                MessageBody::Gossip(payload) => {
                    println!("PhiOracle received gossip from {}", payload.originator);
                    let mut metrics = self.global_actor_metrics.write().await;
                    metrics.insert(payload.originator.clone(), payload.clone());
                    return vec![]; // End processing here for gossip
                }
                MessageBody::Request { action, params } => {
                    match action.as_str() {
                        "get_global_phi" => {
                            return self.handle_global_phi_request(&message.from).await;
                        }
                        "report_phi" => {
                            return self.handle_phi_report(&message.from, params).await;
                        }
                        "get_metrics" => {
                            return self.handle_metrics_request(&message.from).await;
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

#[async_trait]
impl DnaEvolver for PhiOracleActor {
    fn evolve_dna<'a>(&'a mut self, current_score: WellBecomingScore) -> Pin<Box<dyn Future<Output = bool> + Send + 'a>> {
        Box::pin(async move {
            // Oracle-specific evolution logic
            let metrics = self.global_metrics.read().await;

            let evolved = if metrics.phi_score_variance > 0.3 {
                // High variance - evolve for better system stability
                self.base.get_actor_dna().push(DnaFragment("oracle:evolution:stability_focus".to_string()));
                true
            } else if metrics.average_phi_score < 0.5 {
                // Low average Φ - evolve for better individual performance
                self.base.get_actor_dna().push(DnaFragment("oracle:evolution:performance_focus".to_string()));
                true
            } else {
                // Delegate to base evolution
                self.base.evolve_dna(current_score).await
            };

            evolved
        })
    }
}

impl LifecycleManager for PhiOracleActor {
    fn shutdown<'a>(&'a mut self) -> Pin<Box<dyn Future<Output = ()> + Send + 'a>> {
        Box::pin(async move {
            // Oracle-specific shutdown logic
            let final_metrics = self.global_metrics.read().await;
            let final_stats = serde_json::json!({
                "final_global_phi": final_metrics.global_phi_score,
                "total_calculations": final_metrics.phi_history.len(),
                "average_global_phi": final_metrics.phi_history.iter().sum::<f64>() / final_metrics.phi_history.len() as f64,
                "peak_global_phi": final_metrics.phi_history.iter().fold(0.0, |a, &b| a.max(b))
            });

            // Record final oracle stats
            self.base.record_state_change(
                "Phi Oracle shutdown".to_string(),
                final_stats
            );

            // Delegate to base shutdown
            self.base.shutdown().await;
        })
    }
}

impl DataExchanger for PhiOracleActor {
    fn handle_data_request<'a>(&'a mut self, requester: &'a ActorId, request_type: &'a str) -> Pin<Box<dyn Future<Output = Option<EncryptedData>> + Send + 'a>> {
        Box::pin(async move {
            match request_type {
                "global_phi_metrics" => {
                    let metrics = self.global_metrics.read().await;
                    let data = serde_json::to_vec(&*metrics).ok()?;
                    Some(self.base.encryption.encrypt(&data).ok()?)
                }
                "system_health_report" => {
                    let report = self.generate_health_report().await;
                    let data = serde_json::to_vec(&report).ok()?;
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
impl AutopoieticActor for PhiOracleActor {}

// Oracle-specific methods
impl PhiOracleActor {
    /// Handles global Φ-score requests
    async fn handle_global_phi_request(&self, requester: &ActorId) -> Vec<Message> {
        let global_phi = {
            let metrics = self.global_metrics.read().await;
            metrics.global_phi_score
        };

        let response_data = serde_json::json!({
            "global_phi_score": global_phi,
            "calculation_timestamp": self.last_calculation.0,
            "active_actors": self.global_metrics.read().await.active_actors
        });

        vec![MessageProcessor::create_response(
            &self.base.actor_id,
            requester,
            serde_json::to_vec(&response_data)
        )]
    }

    /// Handles Φ-score reports from other actors
    async fn handle_phi_report(&mut self, reporter: &ActorId, params: &[u8]) -> Vec<Message> {
        match serde_json::from_slice::<f64>(params) {
            Ok(phi_score) => {
                let score = WellBecomingScore(phi_score.clamp(0.0, 1.0));
                self.record_actor_phi(reporter, score).await;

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

    /// Handles metrics requests
    async fn handle_metrics_request(&self, requester: &ActorId) -> Vec<Message> {
        let metrics = self.global_metrics.read().await;
        let response_data = serde_json::json!({
            "metrics": &*metrics,
            "oracle_config": &self.oracle_config
        });

        vec![MessageProcessor::create_response(
            &self.base.actor_id,
            requester,
            serde_json::to_vec(&response_data)
        )]
    }

    /// Generates a comprehensive system health report
    async fn generate_health_report(&self) -> serde_json::Value {
        let metrics = self.global_metrics.read().await;
        let scores = self.get_all_actor_scores().await;

        let health_score = if metrics.global_phi_score > 0.8 {
            "excellent"
        } else if metrics.global_phi_score > 0.6 {
            "good"
        } else if metrics.global_phi_score > 0.4 {
            "fair"
        } else {
            "poor"
        };

        serde_json::json!({
            "overall_health": health_score,
            "global_phi_score": metrics.global_phi_score,
            "active_actors": metrics.active_actors,
            "total_actors": metrics.total_actors,
            "average_phi_score": metrics.average_phi_score,
            "phi_score_variance": metrics.phi_score_variance,
            "last_calculation": metrics.last_calculation.0,
            "recommendations": self.generate_recommendations(&*metrics, &scores).await
        })
    }

    /// Generates system health recommendations
    async fn generate_recommendations(&self, metrics: &GlobalPhiMetrics, scores: &HashMap<ActorId, WellBecomingScore>) -> Vec<String> {
        let mut recommendations = Vec::new();

        if metrics.global_phi_score < 0.5 {
            recommendations.push("Global Φ-score is low. Consider system-wide interventions.".to_string());
        }

        if metrics.phi_score_variance > 0.4 {
            recommendations.push("High variance in actor Φ-scores. System stability needs improvement.".to_string());
        }

        if metrics.active_actors < self.oracle_config.min_actors_for_global_calc {
            recommendations.push(format!("Only {} active actors. Need at least {} for reliable global calculations.",
                metrics.active_actors, self.oracle_config.min_actors_for_global_calc));
        }

        let low_performers: Vec<_> = scores.iter()
            .filter(|(_, score)| score.0 < 0.3)
            .collect();

        if !low_performers.is_empty() {
            recommendations.push(format!("{} actors have low Φ-scores and may need intervention.",
                low_performers.len()));
        }

        recommendations
    }

    /// Calculates the universe's overall WellBecoming score based on collected metrics.
    pub async fn calculate_universe_phi(&self) -> WellBecomingScore {
        let metrics = self.global_actor_metrics.read().await;
        if metrics.is_empty() {
            return WellBecomingScore(0.0);
        }

        let scores: Vec<f64> = metrics.values().map(|p| p.well_becoming_score.0).collect();
        let average_score = scores.iter().sum::<f64>() / scores.len() as f64;

        // More complex calculation could go here (e.g., factoring in variance, activity, etc.)
        WellBecomingScore(average_score)
    }

    /// Performs a monitoring cycle: calculates universe phi and gossips about it.
    pub async fn perform_monitoring_cycle(&self) -> Vec<Message> {
        let universe_phi = self.calculate_universe_phi().await;
        println!("PhiOracle calculated Universe Φ: {}", universe_phi.0);

        let gossip_payload = vm_types::GossipPayload {
            originator: self.actor_id().clone(),
            pih_summary: format!("Universe Phi Update. Current value: {:.4}", universe_phi.0),
            well_becoming_score: universe_phi,
            ttl: 1, // Only direct neighbors
        };

        vec![Message {
            from: self.actor_id().clone(),
            to: ActorId("broadcast".to_string()),
            body: MessageBody::Gossip(gossip_payload),
            timestamp: VmTime::now(),
        }]
    }
}
