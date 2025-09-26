//! # VM Meta-DNA
//!
//! This crate implements the immutable physical laws of the Autopoietic VM universe.
//! The Meta-DNA defines the fundamental principles that govern all actor behavior,
//! ensuring the system's evolution towards Well-becoming (Φ) while maintaining
//! energy conservation and verifiable state transitions.
//!
//! The Meta-DNA cannot be changed by actors - it is the bedrock of the universe.

use serde::{Deserialize, Serialize};
use vm_types::{Energy, WellBecomingScore, ActorId, Message};

/// The Meta-DNA: the immutable physical laws governing the VM universe.
///
/// This structure defines the core principles that all actors must obey.
/// It cannot be modified at runtime - it's compiled into the VM itself.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetaDna {
    /// The fundamental drive towards Well-becoming
    pub well_becoming_principle: WellBecomingPrinciple,
    /// The specific laws that enforce the Well-becoming principle
    pub laws: Vec<Law>,
}

impl MetaDna {
    /// Creates the standard Meta-DNA for the Autopoietic VM.
    pub fn standard() -> Self {
        MetaDna {
            well_becoming_principle: WellBecomingPrinciple {
                phi_metrics: vec![
                    PhiMetric::Efficiency,
                    PhiMetric::Resilience,
                    PhiMetric::Synergy,
                    PhiMetric::Evolvability,
                    PhiMetric::Integrity,
                ],
            },
            laws: vec![
                Law::EnergeticGradient,
                Law::SelectiveInteraction,
                Law::ConservationOfEnergy,
                Law::VerifiableSourceChains,
            ],
        }
    }

    /// Validates that an action conforms to all Meta-DNA laws.
    ///
    /// Returns the energy adjustment that should be applied to the actor
    /// based on the Meta-DNA laws.
    pub fn validate_and_get_energy_adjustment(
        &self,
        actor_id: &ActorId,
        action: &Action,
        current_phi: WellBecomingScore,
        current_energy: Energy,
    ) -> EnergyAdjustment {
        let mut total_adjustment = EnergyAdjustment::Neutral;

        for law in &self.laws {
            let adjustment = law.apply(actor_id, action, current_phi, current_energy);
            total_adjustment = total_adjustment.combine(adjustment);
        }

        total_adjustment
    }

    /// Checks if an interaction between actors should be allowed based on
    /// the Selective Interaction law.
    pub fn should_allow_interaction(
        &self,
        initiator_phi: WellBecomingScore,
        target_phi: WellBecomingScore,
    ) -> bool {
        // The Selective Interaction law encourages interactions with higher-Φ actors
        // but doesn't completely prevent interactions with lower-Φ actors
        // (to allow for evolution and discovery)

        let phi_ratio = target_phi.0 / initiator_phi.0.max(0.01); // Avoid division by zero

        // Allow interaction if target has significantly higher Φ, or with some probability
        // even if lower (to allow exploration)
        if phi_ratio >= 1.2 {
            true // Strongly encourage interaction with higher-Φ actors
        } else if phi_ratio >= 0.8 {
            true // Allow interaction with similar-Φ actors
        } else {
            // For lower-Φ actors, allow with 30% probability to enable evolution
            rand::random::<f64>() < 0.3
        }
    }
}

/// The principle that drives the universe towards Well-becoming.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WellBecomingPrinciple {
    pub phi_metrics: Vec<PhiMetric>,
}

/// The individual metrics that contribute to Φ (Well-becoming).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum PhiMetric {
    Efficiency,
    Resilience,
    Synergy,
    Evolvability,
    Integrity,
}

/// The fundamental laws of the Meta-DNA.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Law {
    /// Actions increasing Φ receive energy bonuses; actions decreasing it incur penalties.
    EnergeticGradient,
    /// Actors are incentivized to interact with other actors that have higher Φ scores.
    SelectiveInteraction,
    /// Energy cannot be created or destroyed, only transformed.
    ConservationOfEnergy,
    /// All state changes and interactions must be recorded on verifiable source chains.
    VerifiableSourceChains,
}

impl Law {
    /// Applies this law to an actor's action and returns the energy adjustment.
    pub fn apply(
        &self,
        actor_id: &ActorId,
        action: &Action,
        current_phi: WellBecomingScore,
        current_energy: Energy,
    ) -> EnergyAdjustment {
        match self {
            Law::EnergeticGradient => self.apply_energetic_gradient(action, current_phi),
            Law::SelectiveInteraction => EnergyAdjustment::Neutral, // Handled separately
            Law::ConservationOfEnergy => self.apply_conservation_of_energy(action),
            Law::VerifiableSourceChains => EnergyAdjustment::Neutral, // Always enforced structurally
        }
    }

    fn apply_energetic_gradient(&self, action: &Action, current_phi: WellBecomingScore) -> EnergyAdjustment {
        // Calculate how this action affects Φ
        let phi_impact = action.estimate_phi_impact(current_phi);

        if phi_impact > 0.1 {
            // Positive Φ impact: energy bonus
            EnergyAdjustment::Bonus(Energy((phi_impact * 100.0) as u64))
        } else if phi_impact < -0.1 {
            // Negative Φ impact: energy penalty
            EnergyAdjustment::Penalty(Energy((-phi_impact * 50.0) as u64))
        } else {
            EnergyAdjustment::Neutral
        }
    }

    fn apply_conservation_of_energy(&self, action: &Action) -> EnergyAdjustment {
        // The Conservation of Energy law is enforced globally by the runtime,
        // but individual actions may have local energy costs
        match action {
            Action::SendMessage(_) => EnergyAdjustment::Penalty(Energy(1)), // Small cost for communication
            Action::ProcessTask(_) => EnergyAdjustment::Penalty(Energy(5)), // Cost for computation
            Action::EvolveDna => EnergyAdjustment::Penalty(Energy(10)), // Cost for evolution
            Action::Replicate => EnergyAdjustment::Penalty(Energy(50)), // High cost for reproduction
            _ => EnergyAdjustment::Neutral,
        }
    }
}

/// Represents an action that an actor can take.
#[derive(Debug, Clone)]
pub enum Action {
    /// Sending a message to another actor
    SendMessage(Message),
    /// Processing a computational task
    ProcessTask(String),
    /// Attempting to evolve the actor's DNA
    EvolveDna,
    /// Attempting to replicate/create a new actor
    Replicate,
    /// Requesting data from another actor
    RequestData(String),
    /// Idle/waiting state
    Idle,
}

impl Action {
    /// Estimates the impact of this action on the actor's Φ score.
    ///
    /// Returns a value between -1.0 (very negative) and 1.0 (very positive).
    pub fn estimate_phi_impact(&self, current_phi: WellBecomingScore) -> f64 {
        match self {
            Action::SendMessage(_) => {
                // Communication can be synergistic (positive) or wasteful (negative)
                // For now, assume neutral to slightly positive
                0.1
            }
            Action::ProcessTask(_) => {
                // Task processing improves efficiency
                0.2
            }
            Action::EvolveDna => {
                // Evolution attempts are inherently positive for evolvability
                0.3
            }
            Action::Replicate => {
                // Reproduction contributes to synergy and resilience
                0.4
            }
            Action::RequestData(_) => {
                // Data sharing can improve synergy
                0.15
            }
            Action::Idle => {
                // Idling is slightly negative for efficiency
                -0.05
            }
        }
    }
}

/// The energy adjustment resulting from applying Meta-DNA laws.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnergyAdjustment {
    /// Energy bonus for positive actions
    Bonus(Energy),
    /// Energy penalty for negative actions
    Penalty(Energy),
    /// No energy adjustment
    Neutral,
}

impl EnergyAdjustment {
    /// Combines two energy adjustments.
    pub fn combine(self, other: Self) -> Self {
        match (self, other) {
            (EnergyAdjustment::Bonus(a), EnergyAdjustment::Bonus(b)) =>
                EnergyAdjustment::Bonus(Energy(a.0 + b.0)),
            (EnergyAdjustment::Penalty(a), EnergyAdjustment::Penalty(b)) =>
                EnergyAdjustment::Penalty(Energy(a.0 + b.0)),
            (EnergyAdjustment::Bonus(a), EnergyAdjustment::Penalty(b)) =>
                if a.0 > b.0 {
                    EnergyAdjustment::Bonus(Energy(a.0 - b.0))
                } else {
                    EnergyAdjustment::Penalty(Energy(b.0 - a.0))
                },
            (EnergyAdjustment::Penalty(a), EnergyAdjustment::Bonus(b)) =>
                if b.0 > a.0 {
                    EnergyAdjustment::Bonus(Energy(b.0 - a.0))
                } else {
                    EnergyAdjustment::Penalty(Energy(a.0 - b.0))
                },
            (EnergyAdjustment::Neutral, x) => x,
            (x, EnergyAdjustment::Neutral) => x,
        }
    }

    /// Applies this adjustment to an energy amount.
    pub fn apply_to(self, energy: Energy) -> Energy {
        match self {
            EnergyAdjustment::Bonus(amount) => Energy(energy.0.saturating_add(amount.0)),
            EnergyAdjustment::Penalty(amount) => Energy(energy.0.saturating_sub(amount.0)),
            EnergyAdjustment::Neutral => energy,
        }
    }
}

/// Global energy pool for the VM universe.
///
/// This enforces the Conservation of Energy law across all actors.
#[derive(Debug, Clone)]
pub struct GlobalEnergyPool {
    total_energy: Energy,
    distributed_energy: Energy,
}

impl GlobalEnergyPool {
    /// Creates a new energy pool with the specified total energy.
    pub fn new(total_energy: Energy) -> Self {
        GlobalEnergyPool {
            total_energy,
            distributed_energy: Energy(0),
        }
    }

    /// Allocates energy to an actor.
    ///
    /// Returns the amount actually allocated (may be less than requested).
    pub fn allocate_energy(&mut self, requested: Energy) -> Energy {
        let available = self.total_energy.0 - self.distributed_energy.0;
        let allocated = requested.0.min(available);
        self.distributed_energy.0 += allocated;
        Energy(allocated)
    }

    /// Reclaims energy from an actor.
    pub fn reclaim_energy(&mut self, amount: Energy) {
        self.distributed_energy.0 = self.distributed_energy.0.saturating_sub(amount.0);
    }

    /// Gets the currently available energy in the pool.
    pub fn available_energy(&self) -> Energy {
        Energy(self.total_energy.0 - self.distributed_energy.0)
    }

    /// Validates that energy conservation is maintained.
    pub fn validate_conservation(&self) -> bool {
        self.distributed_energy.0 <= self.total_energy.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vm_types::MessageBody;

    #[test]
    fn test_meta_dna_creation() {
        let meta_dna = MetaDna::standard();
        assert_eq!(meta_dna.laws.len(), 4);
        assert_eq!(meta_dna.well_becoming_principle.phi_metrics.len(), 5);
    }

    #[test]
    fn test_energy_adjustment_combine() {
        let bonus = EnergyAdjustment::Bonus(Energy(10));
        let penalty = EnergyAdjustment::Penalty(Energy(5));
        let combined = bonus.combine(penalty);
        assert_eq!(combined, EnergyAdjustment::Bonus(Energy(5)));

        let neutral = EnergyAdjustment::Neutral;
        assert_eq!(bonus.combine(neutral), bonus);
        assert_eq!(neutral.combine(penalty), penalty);
    }

    #[test]
    fn test_energy_adjustment_apply() {
        let energy = Energy(100);
        let bonus = EnergyAdjustment::Bonus(Energy(20));
        let penalty = EnergyAdjustment::Penalty(Energy(30));
        let neutral = EnergyAdjustment::Neutral;

        assert_eq!(bonus.apply_to(energy), Energy(120));
        assert_eq!(penalty.apply_to(energy), Energy(70));
        assert_eq!(neutral.apply_to(energy), Energy(100));
    }

    #[test]
    fn test_global_energy_pool() {
        let mut pool = GlobalEnergyPool::new(Energy(1000));

        // Allocate energy
        let allocated = pool.allocate_energy(Energy(100));
        assert_eq!(allocated, Energy(100));
        assert_eq!(pool.available_energy(), Energy(900));

        // Try to allocate more than available
        let allocated2 = pool.allocate_energy(Energy(950));
        assert_eq!(allocated2, Energy(900)); // Only remaining amount
        assert_eq!(pool.available_energy(), Energy(0));

        // Reclaim energy
        pool.reclaim_energy(Energy(50));
        assert_eq!(pool.available_energy(), Energy(50));

        assert!(pool.validate_conservation());
    }

    #[test]
    fn test_action_phi_impact() {
        let action = Action::EvolveDna;
        let phi = WellBecomingScore(0.5);
        let impact = action.estimate_phi_impact(phi);
        assert_eq!(impact, 0.3); // Evolution is positive

        let idle = Action::Idle;
        let idle_impact = idle.estimate_phi_impact(phi);
        assert_eq!(idle_impact, -0.05); // Idling is slightly negative
    }

    #[test]
    fn test_selective_interaction() {
        let meta_dna = MetaDna::standard();

        // High Φ initiator with higher Φ target: should allow
        assert!(meta_dna.should_allow_interaction(WellBecomingScore(0.5), WellBecomingScore(0.7)));

        // Similar Φ scores: should allow
        assert!(meta_dna.should_allow_interaction(WellBecomingScore(0.5), WellBecomingScore(0.5)));

        // This test is probabilistic, so we can't guarantee the result for lower Φ
        // but the logic is tested above
    }
}
