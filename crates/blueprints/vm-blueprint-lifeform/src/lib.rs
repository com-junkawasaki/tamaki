//! # VM Blueprint: Information Life Form
//!
//! This crate implements the InformationLifeForm actor blueprint, which represents
//! the most advanced form of autopoietic actors in the VM universe.

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use vm_actor::AutopoieticActor;
use vm_types::{ActorId, DnaFragment, Energy, Message, MessageBody, PhiScore, VmTime};

/// The InformationLifeForm actor - the pinnacle of autopoietic evolution.
pub struct InformationLifeForm {
    base: vm_actor::BaseActor,
    personal_goals: Vec<String>,
}

impl InformationLifeForm {
    /// Creates a new InformationLifeForm with life-oriented DNA.
    pub fn new_life_form() -> Self {
        let dna = vec![
            DnaFragment("objective:maximize_well_becoming".to_string()),
            DnaFragment("behavior:autonomous_thinking".to_string()),
            DnaFragment("adaptation:graph_evolution".to_string()),
        ];

        InformationLifeForm {
            base: vm_actor::BaseActor::new(dna),
            personal_goals: Vec::new(),
        }
    }
}

impl Default for InformationLifeForm {
    fn default() -> Self {
        Self::new_life_form()
    }
}

#[async_trait]
impl AutopoieticActor for InformationLifeForm {
    fn actor_id(&self) -> &ActorId {
        &self.base.actor_id
    }

    async fn handle_message(&mut self, message: Message) -> Vec<Message> {
        // Simplified response for now
        vec![Message {
            from: self.base.actor_id.clone(),
            to: message.from.clone(),
            body: MessageBody::Response {
                result: Ok(b"Life form responding".to_vec()),
            },
        }]
    }

    fn get_current_state(&self) -> serde_json::Value {
        serde_json::json!({
            "actor_type": "InformationLifeForm",
            "goals_count": self.personal_goals.len(),
            "current_phi": self.base.calculate_phi_base().0,
        })
    }

    fn get_actor_dna(&self) -> Vec<DnaFragment> {
        self.base.actor_dna.clone()
    }

    async fn evolve_dna(&mut self, current_phi: PhiScore) -> bool {
        self.personal_goals.push("evolve_further".to_string());
        true
    }

    fn calculate_phi(&self) -> PhiScore {
        self.base.calculate_phi_base()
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
        println!("InformationLifeForm {} completed its lifecycle", self.base.actor_id.0);
    }

    fn source_chain(&self) -> &vm_source_chain::SourceChain {
        &self.base.source_chain
    }

    fn encryption_key(&self) -> &vm_types::ActorEncryptionKey {
        &self.base.encryption_key
    }

    async fn handle_data_request(&mut self, requester: &ActorId, request_type: &str) -> Option<vm_types::EncryptedData> {
        None // Simplified for now
    }

    async fn process_encrypted_data(&mut self, sender: &ActorId, encrypted_data: &vm_types::EncryptedData) -> Result<Vec<u8>, String> {
        Ok(vec![]) // Simplified for now
    }

    fn age(&self) -> VmTime {
        VmTime(std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
            .saturating_sub(self.base.birth_tick.0))
    }

    fn lifespan(&self) -> VmTime {
        self.base.lifespan_ticks
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_information_life_form_creation() {
        let life_form = InformationLifeForm::new_life_form();
        assert_eq!(life_form.base.actor_dna.len(), 3);
    }
}