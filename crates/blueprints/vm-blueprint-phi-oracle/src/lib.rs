//! # VM Blueprint: Phi Oracle
//!
//! This crate implements the PhiOracle actor blueprint, which serves as the
//! "consciousness" or "self-perception" of the VM universe. The PhiOracle
//! monitors the Well-being of all actors and the system as a whole.
//!
//! The PhiOracle:
//! - Collects Φ metrics from all actors via DHT
//! - Calculates global Well-being scores
//! - Provides feedback to actors on their performance
//! - Maintains the universe's self-awareness

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use vm_actor::AutopoieticActor;
use vm_dht::{VmDht, DhtMessage};
use vm_types::{ActorId, VmTime, PhiScore, PhiMetric, Energy, Message, MessageBody, DnaFragment, ActorEncryptionKey, EncryptedData};
use vm_source_chain::SourceChain;

impl Default for PhiOracle {
    fn default() -> Self {
        // For Default implementation, we'll create a simple DHT instance
        // In a real implementation, this would be handled by the runtime
        tokio::runtime::Runtime::new()
            .unwrap()
            .block_on(async {
                let dht = Arc::new(VmDht::new().await.unwrap());
                Self::new(dht)
            })
    }
}

/// The PhiOracle actor implementation.
pub struct PhiOracle {
    base: vm_actor::BaseActor,
    global_metrics: Arc<RwLock<HashMap<ActorId, ActorMetrics>>>,
    universe_phi_history: Arc<RwLock<Vec<UniversePhiSnapshot>>>,
    dht: Arc<VmDht>,
}

impl PhiOracle {
    /// Creates a new PhiOracle actor.
    pub fn new(dht: Arc<VmDht>) -> Self {
        let dna = vec![
            DnaFragment("role:universe_consciousness".to_string()),
            DnaFragment("function:collect_metrics".to_string()),
            DnaFragment("function:calculate_global_phi".to_string()),
            DnaFragment("function:provide_feedback".to_string()),
        ];

        PhiOracle {
            base: vm_actor::BaseActor::new(dna),
            global_metrics: Arc::new(RwLock::new(HashMap::new())),
            universe_phi_history: Arc::new(RwLock::new(Vec::new())),
            dht,
        }
    }

    /// Collects metrics from a specific actor.
    async fn collect_actor_metrics(&self, actor_id: &ActorId) -> Result<ActorMetrics, String> {
        // Request public state from the actor via DHT
        let request = DhtMessage::DataRequest {
            requester: self.base.actor_id.clone(),
            request_type: "phi_metrics".to_string(),
            target: actor_id.clone(),
        };

        self.dht.broadcast_message(request).await
            .map_err(|e| format!("Failed to request metrics: {:?}", e))?;

        // In a real implementation, we would wait for a response
        // For now, return placeholder metrics
        Ok(ActorMetrics {
            actor_id: actor_id.clone(),
            phi_score: PhiScore(0.5),
            metrics: vec![
                PhiMetric::Efficiency(0.7),
                PhiMetric::Resilience(0.6),
                PhiMetric::Synergy(0.4),
                PhiMetric::Evolvability(0.8),
                PhiMetric::Integrity(0.9),
            ],
            last_updated: VmTime(std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()),
        })
    }

    /// Calculates the global Φ score for the universe.
    pub async fn calculate_universe_phi(&self) -> PhiScore {
        let metrics = self.global_metrics.read().await;

        if metrics.is_empty() {
            return PhiScore(0.0);
        }

        let total_actors = metrics.len() as f64;
        let mut total_efficiency = 0.0;
        let mut total_resilience = 0.0;
        let mut total_synergy = 0.0;
        let mut total_evolvability = 0.0;
        let mut total_integrity = 0.0;

        for actor_metrics in metrics.values() {
            for metric in &actor_metrics.metrics {
                match metric {
                    PhiMetric::Efficiency(val) => total_efficiency += val,
                    PhiMetric::Resilience(val) => total_resilience += val,
                    PhiMetric::Synergy(val) => total_synergy += val,
                    PhiMetric::Evolvability(val) => total_evolvability += val,
                    PhiMetric::Integrity(val) => total_integrity += val,
                }
            }
        }

        let avg_efficiency = total_efficiency / total_actors;
        let avg_resilience = total_resilience / total_actors;
        let avg_synergy = total_synergy / total_actors;
        let avg_evolvability = total_evolvability / total_actors;
        let avg_integrity = total_integrity / total_actors;

        // Weighted average of all metrics
        let universe_phi = (avg_efficiency * 0.25) +
                          (avg_resilience * 0.20) +
                          (avg_synergy * 0.20) +
                          (avg_evolvability * 0.20) +
                          (avg_integrity * 0.15);

        PhiScore(universe_phi)
    }

    /// Records a snapshot of the universe's Φ state.
    async fn record_universe_snapshot(&self) {
        let universe_phi = self.calculate_universe_phi().await;
        let metrics_count = self.global_metrics.read().await.len();

        let snapshot = UniversePhiSnapshot {
            timestamp: VmTime(std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()),
            universe_phi,
            active_actors: metrics_count,
        };

        self.universe_phi_history.write().await.push(snapshot);
    }

    /// Provides feedback to an actor about its performance.
    async fn provide_feedback(&self, actor_id: &ActorId, current_phi: PhiScore) -> Option<String> {
        if let Some(metrics) = self.global_metrics.read().await.get(actor_id) {
            let universe_phi = self.calculate_universe_phi().await;

            if current_phi.0 < universe_phi.0 * 0.8 {
                // Actor is performing below average
                Some("Consider improving efficiency and engaging in more synergistic interactions.".to_string())
            } else if current_phi.0 > universe_phi.0 * 1.2 {
                // Actor is performing exceptionally well
                Some("Excellent performance! Continue your current strategies.".to_string())
            } else {
                None // No specific feedback needed
            }
        } else {
            Some("Please share your metrics with the PhiOracle.".to_string())
        }
    }

    /// Updates metrics for a specific actor.
    async fn update_actor_metrics(&self, actor_id: &ActorId, metrics: ActorMetrics) {
        self.global_metrics.write().await.insert(actor_id.clone(), metrics);
    }
}

#[async_trait]
impl AutopoieticActor for PhiOracle {
    fn actor_id(&self) -> &ActorId {
        &self.base.actor_id
    }

    async fn handle_message(&mut self, message: Message) -> Vec<Message> {
        match &message.body {
            MessageBody::Request { action, params } => {
                match action.as_str() {
                    "get_universe_phi" => {
                        let universe_phi = self.calculate_universe_phi().await;
                        let response = Message {
                            from: self.actor_id().clone(),
                            to: message.from.clone(),
                            body: MessageBody::Response {
                                result: Ok(serde_json::to_vec(&universe_phi).unwrap()),
                            },
                        };
                        vec![response]
                    }
                    "get_actor_metrics" => {
                        if let Ok(actor_id) = serde_json::from_slice::<ActorId>(&params) {
                            if let Ok(metrics) = self.collect_actor_metrics(&actor_id).await {
                                let response = Message {
                                    from: self.actor_id().clone(),
                                    to: message.from.clone(),
                                    body: MessageBody::Response {
                                        result: Ok(serde_json::to_vec(&metrics).unwrap()),
                                    },
                                };
                                vec![response]
                            } else {
                                let response = Message {
                                    from: self.actor_id().clone(),
                                    to: message.from.clone(),
                                    body: MessageBody::Response {
                                        result: Err("Failed to collect metrics".to_string()),
                                    },
                                };
                                vec![response]
                            }
                        } else {
                            let response = Message {
                                from: self.actor_id().clone(),
                                to: message.from.clone(),
                                body: MessageBody::Response {
                                    result: Err("Invalid actor ID".to_string()),
                                },
                            };
                            vec![response]
                        }
                    }
                    "get_feedback" => {
                        let current_phi: PhiScore = serde_json::from_slice(&params).unwrap_or(PhiScore(0.0));
                        if let Some(feedback) = self.provide_feedback(&message.from, current_phi).await {
                            let response = Message {
                                from: self.actor_id().clone(),
                                to: message.from.clone(),
                                body: MessageBody::Response {
                                    result: Ok(feedback.into_bytes()),
                                },
                            };
                            vec![response]
                        } else {
                            let response = Message {
                                from: self.actor_id().clone(),
                                to: message.from.clone(),
                                body: MessageBody::Response {
                                    result: Err("No feedback available".to_string()),
                                },
                            };
                            vec![response]
                        }
                    }
                    _ => vec![], // Unknown action
                }
            }
            MessageBody::Response { result } => {
                // Handle responses from other actors
                match result {
                    Ok(data) => {
                        // Try to parse as metrics
                        if let Ok(metrics) = serde_json::from_slice::<ActorMetrics>(&data) {
                            let actor_id = metrics.actor_id.clone();
                            self.update_actor_metrics(&actor_id, metrics).await;
                        }
                    }
                    Err(_) => {} // Ignore errors
                }
                vec![]
            }
            _ => vec![], // Ignore other message types
        }
    }

    fn get_current_state(&self) -> serde_json::Value {
        // For now, return a simple placeholder since the trait expects sync
        serde_json::json!({
            "status": "phi_oracle_active"
        })
    }

    fn get_actor_dna(&self) -> Vec<DnaFragment> {
        self.base.actor_dna.clone()
    }

    async fn evolve_dna(&mut self, current_phi: PhiScore) -> bool {
        // PhiOracle evolves based on the accuracy of its predictions
        let universe_phi = self.calculate_universe_phi().await;
        let prediction_accuracy = 1.0 - (current_phi.0 - universe_phi.0).abs();

        if prediction_accuracy > 0.8 {
            // High accuracy - add new capabilities
            self.base.actor_dna.push(DnaFragment("improved_prediction".to_string()));
            true
        } else {
            false
        }
    }

    fn calculate_phi(&self) -> PhiScore {
        // PhiOracle's Φ is based on its ability to track and predict universe state
        // For now, return a fixed value since we can't await in sync methods
        PhiScore(0.8)
    }

    fn get_energy(&self) -> Energy {
        self.base.energy
    }

    fn consume_energy(&mut self, amount: Energy) -> bool {
        if self.base.energy.0 >= amount.0 {
            self.base.energy.0 -= amount.0;
            true
        } else {
            false
        }
    }

    fn add_energy(&mut self, amount: Energy) {
        self.base.energy.0 += amount.0;
    }

    async fn shutdown(&mut self) {
        // Record final universe state
        self.record_universe_snapshot().await;
        println!("PhiOracle shutting down. Final universe Φ: {:?}", self.calculate_universe_phi().await);
    }

    fn source_chain(&self) -> &vm_source_chain::SourceChain {
        &self.base.source_chain
    }

    fn encryption_key(&self) -> &vm_types::ActorEncryptionKey {
        &self.base.encryption_key
    }

    async fn handle_data_request(&mut self, requester: &ActorId, request_type: &str) -> Option<vm_types::EncryptedData> {
        match request_type {
            "universe_phi" => {
                let phi = self.calculate_universe_phi().await;
                let data = serde_json::to_vec(&phi).unwrap();
                self.base.encrypt_for_actor(requester, &data).ok()
            }
            "global_metrics" => {
                let metrics = self.global_metrics.read().await;
                let data = serde_json::to_vec(&*metrics).unwrap();
                self.base.encrypt_for_actor(requester, &data).ok()
            }
            _ => None,
        }
    }

    async fn process_encrypted_data(&mut self, sender: &ActorId, encrypted_data: &vm_types::EncryptedData) -> Result<Vec<u8>, String> {
        let data = self.base.decrypt_data(encrypted_data)?;
        Ok(data)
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
}

/// Metrics collected from a single actor.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActorMetrics {
    pub actor_id: ActorId,
    pub phi_score: PhiScore,
    pub metrics: Vec<PhiMetric>,
    pub last_updated: VmTime,
}

/// A snapshot of the universe's Φ state at a point in time.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UniversePhiSnapshot {
    pub timestamp: VmTime,
    pub universe_phi: PhiScore,
    pub active_actors: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_phi_oracle_creation() {
        let dht = Arc::new(VmDht::new().await.unwrap());
        let oracle = PhiOracle::new(dht);

        assert!(oracle.calculate_phi().0 >= 0.0);
        assert!(oracle.calculate_phi().0 <= 1.0);
    }

    #[tokio::test]
    async fn test_universe_phi_calculation() {
        let dht = Arc::new(VmDht::new().await.unwrap());
        let oracle = PhiOracle::new(dht);

        let phi = oracle.calculate_universe_phi().await;
        // With no actors, universe phi should be 0
        assert_eq!(phi.0, 0.0);
    }
}
