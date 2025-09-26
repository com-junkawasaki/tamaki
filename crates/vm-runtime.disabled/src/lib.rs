//! # VM Runtime
//!
//! This crate implements the runtime environment for the Autopoietic VM.
//! It manages the global state, executes actors, enforces the Meta-DNA laws,
//! and handles the overall lifecycle of the VM universe.
//!
//! The runtime is responsible for:
//! - Managing the global energy pool
//! - Advancing VM time and handling actor lifecycles
//! - Enforcing Meta-DNA laws on actor actions
//! - Routing messages between actors
//! - Managing actor creation and death

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::{mpsc, RwLock};
use vm_actor::AutopoieticActor;
use vm_dht::{VmDht, DhtMessage};
use vm_meta_dna::{MetaDna, GlobalEnergyPool};
use vm_types::{ActorId, Energy, VmTime, Message, BASE_LIFESPAN_IN_NANOS};

/// The main VM runtime instance.
pub struct VmRuntime {
    meta_dna: MetaDna,
    global_energy_pool: Arc<RwLock<GlobalEnergyPool>>,
    actors: Arc<RwLock<HashMap<ActorId, Box<dyn AutopoieticActor>>>>,
    dht: Arc<VmDht>,
    current_tick: VmTime,
    message_tx: mpsc::UnboundedSender<RuntimeMessage>,
    message_rx: mpsc::UnboundedReceiver<RuntimeMessage>,
    is_running: Arc<RwLock<bool>>,
}

impl VmRuntime {
    /// Creates a new VM runtime instance.
    pub async fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let meta_dna = MetaDna::standard();
        let global_energy_pool = Arc::new(RwLock::new(GlobalEnergyPool::new(Energy(1_000_000_000)))); // 1 billion energy units
        let actors = Arc::new(RwLock::new(HashMap::new()));
        let dht = Arc::new(VmDht::new().await?);
        let current_tick = VmTime(std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos());

        let (message_tx, message_rx) = mpsc::unbounded_channel();
        let is_running = Arc::new(RwLock::new(false));

        Ok(VmRuntime {
            meta_dna,
            global_energy_pool,
            actors,
            dht,
            current_tick,
            message_tx,
            message_rx,
            is_running,
        })
    }

    /// Starts the VM runtime.
    pub async fn start(&self) -> Result<(), Box<dyn std::error::Error>> {
        *self.is_running.write().await = true;

        // Start the DHT
        self.dht.start().await?;

        // Start the main runtime loop
        let runtime = Arc::new(unsafe { std::ptr::read(self as *const Self) });
        tokio::spawn(async move {
            runtime.run().await;
        });

        Ok(())
    }

    /// Stops the VM runtime.
    pub async fn stop(&self) {
        *self.is_running.write().await = false;
    }

    /// Creates a new actor and adds it to the VM.
    pub async fn create_actor<T>(&self, actor_dna: Vec<vm_types::DnaFragment>) -> Result<ActorId, Box<dyn std::error::Error>>
    where
        T: AutopoieticActor + Default + 'static,
    {
        let actor = T::default();
        let actor_id = actor.actor_id().clone();

        // Allocate initial energy
        let initial_energy = self.global_energy_pool.write().await.allocate_energy(Energy(1000))?;

        // Add energy to the actor
        let mut actor_mut = actor; // This would need proper implementation
        // For now, assume we can modify the actor's energy

        // Register with DHT
        let actor_info = vm_dht::ActorInfo {
            actor_id: actor_id.clone(),
            public_state: actor.get_current_state(),
            last_seen: VmTime(std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()),
            peer_id: "local_peer".to_string(), // Would be actual peer ID in real implementation
            network_address: "local".to_string(),
        };

        self.dht.register_actor(actor_info).await?;

        // Store the actor
        self.actors.write().await.insert(actor_id.clone(), Box::new(actor));

        Ok(actor_id)
    }

    /// Sends a message to an actor.
    pub async fn send_message(&self, to: &ActorId, message: Message) -> Result<(), Box<dyn std::error::Error>> {
        if let Some(actor) = self.actors.read().await.get(to) {
            let mut actor_mut = actor; // Need proper mutable access
            let responses = actor_mut.handle_message(message).await;

            // Handle responses
            for response in responses {
                // Route responses back or to other actors
                self.route_message(response).await?;
            }
        }

        Ok(())
    }

    /// Routes a message within the VM.
    async fn route_message(&self, message: Message) -> Result<(), Box<dyn std::error::Error>> {
        match message.to.0.as_str() {
            "dht" => {
                // Broadcast via DHT
                let dht_message = DhtMessage::ActorToActorMessage {
                    from: message.from.clone(),
                    to: message.to.clone(),
                    payload: message.body.into(), // Convert MessageBody to bytes
                };
                self.dht.broadcast_message(dht_message).await?;
            }
            _ => {
                // Send to specific actor
                self.send_message(&message.to, message).await?;
            }
        }

        Ok(())
    }

    /// Runs the main VM loop.
    async fn run(&self) {
        let actors = Arc::clone(&self.actors);
        let is_running = Arc::clone(&self.is_running);
        let message_tx = self.message_tx.clone();

        while *is_running.read().await {
            // Advance time
            self.current_tick = VmTime(std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos());

            // Check for dead actors
            self.check_dead_actors().await;

            // Process actor actions
            self.process_actor_actions().await;

            // Handle incoming DHT messages
            self.process_dht_messages().await;

            // Sleep for a short duration to avoid busy looping
            tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
        }
    }

    /// Checks for actors that have exceeded their lifespan and removes them.
    async fn check_dead_actors(&self) {
        let mut dead_actors = Vec::new();
        let current_time = self.current_tick;

        {
            let actors = self.actors.read().await;
            for (actor_id, actor) in actors.iter() {
                let age = actor.age();
                if age.0 > BASE_LIFESPAN_IN_NANOS {
                    dead_actors.push(actor_id.clone());
                }
            }
        }

        for actor_id in dead_actors {
            self.kill_actor(&actor_id).await;
        }
    }

    /// Kills an actor and recycles its resources.
    async fn kill_actor(&self, actor_id: &ActorId) {
        if let Some(actor) = self.actors.write().await.remove(actor_id) {
            // Reclaim energy
            let actor_energy = actor.get_energy();
            self.global_energy_pool.write().await.reclaim_energy(actor_energy);

            // Record death in actor's source chain
            let mut actor_mut = actor;
            actor_mut.shutdown().await;

            println!("Actor {} has died at age {:?}", actor_id.0, actor.age());
        }
    }

    /// Processes actions for all active actors.
    async fn process_actor_actions(&self) {
        let actors = self.actors.read().await;
        for (actor_id, actor) in actors.iter() {
            // Basic action processing - in a real implementation,
            // this would involve more sophisticated scheduling
            let age = actor.age();
            let phi = actor.calculate_phi();

            // Apply Meta-DNA laws and get energy adjustments
            let action = vm_meta_dna::Action::Idle; // Placeholder
            let energy_adjustment = self.meta_dna.validate_and_get_energy_adjustment(
                actor_id,
                &action,
                phi,
                actor.get_energy(),
            );

            // Apply energy adjustment
            if let Some(mut actor_mut) = self.actors.write().await.get_mut(actor_id) {
                let new_energy = energy_adjustment.apply_to(actor.get_energy());
                // Update actor energy (would need a method for this)
            }
        }
    }

    /// Processes incoming DHT messages.
    async fn process_dht_messages(&self) {
        while let Ok(message) = self.dht.message_receiver().try_recv() {
            match message {
                DhtMessage::ActorToActorMessage { from, to, payload } => {
                    let vm_message = Message {
                        from,
                        to,
                        body: vm_types::MessageBody::Request {
                            action: "dht_message".to_string(),
                            params: payload,
                        },
                    };

                    let _ = self.send_message(&to, vm_message).await;
                }
                DhtMessage::ActorAnnouncement(actor_info) => {
                    println!("Received announcement from actor: {}", actor_info.actor_id.0);
                }
                DhtMessage::DataRequest { requester, request_type, target } => {
                    if let Some(actor) = self.actors.read().await.get(&target) {
                        if let Some(mut actor_mut) = self.actors.write().await.get_mut(&target) {
                            if let Some(encrypted_data) = actor_mut.handle_data_request(&requester, &request_type).await {
                                let response = DhtMessage::DataResponse {
                                    responder: target,
                                    requester,
                                    encrypted_data: encrypted_data.ciphertext, // Simplified
                                };

                                let _ = self.dht.broadcast_message(response).await;
                            }
                        }
                    }
                }
                _ => {
                    // Handle other message types
                }
            }
        }
    }
}

/// Messages internal to the runtime.
#[derive(Debug, Clone)]
pub enum RuntimeMessage {
    CreateActor {
        actor_type: String,
        dna: Vec<vm_types::DnaFragment>,
        respond_to: mpsc::UnboundedSender<ActorId>,
    },
    SendMessage {
        to: ActorId,
        message: Message,
    },
    Shutdown,
}

/// Helper function to create a simple actor for testing.
pub fn create_test_actor(dna: Vec<vm_types::DnaFragment>) -> impl AutopoieticActor {
    // This would create a concrete actor implementation
    // For now, this is a placeholder
    TestActor { base: vm_actor::BaseActor::new(dna) }
}

struct TestActor {
    base: vm_actor::BaseActor,
}

impl AutopoieticActor for TestActor {
    fn actor_id(&self) -> &ActorId {
        &self.base.actor_id
    }

    async fn handle_message(&mut self, message: Message) -> Vec<Message> {
        // Simple echo implementation
        vec![Message {
            from: self.actor_id().clone(),
            to: message.from,
            body: vm_types::MessageBody::Response {
                result: Ok(b"echo".to_vec()),
            },
        }]
    }

    fn get_current_state(&self) -> serde_json::Value {
        self.base.get_current_state()
    }

    fn get_actor_dna(&self) -> Vec<vm_types::DnaFragment> {
        self.base.get_actor_dna()
    }

    async fn evolve_dna(&mut self, current_phi: vm_types::PhiScore) -> bool {
        // Simple evolution
        self.base.actor_dna.push(vm_types::DnaFragment("evolved".to_string()));
        true
    }

    fn calculate_phi(&self) -> vm_types::PhiScore {
        self.base.calculate_phi()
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
        // Simple shutdown
    }

    fn source_chain(&self) -> &vm_source_chain::SourceChain {
        &self.base.source_chain
    }

    fn encryption_key(&self) -> &vm_types::ActorEncryptionKey {
        &self.base.encryption_key
    }

    async fn handle_data_request(&mut self, requester: &ActorId, request_type: &str) -> Option<vm_types::EncryptedData> {
        self.base.handle_data_request(requester, request_type).await
    }

    async fn process_encrypted_data(&mut self, sender: &ActorId, encrypted_data: &vm_types::EncryptedData) -> Result<Vec<u8>, String> {
        self.base.process_encrypted_data(sender, encrypted_data).await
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

    #[tokio::test]
    async fn test_runtime_creation() {
        let runtime = VmRuntime::new().await;
        assert!(runtime.is_ok());
    }

    #[tokio::test]
    async fn test_actor_creation() {
        let runtime = VmRuntime::new().await.unwrap();

        let dna = vec![
            vm_types::DnaFragment("test_dna_1".to_string()),
            vm_types::DnaFragment("test_dna_2".to_string()),
        ];

        let actor_id = runtime.create_actor::<TestActor>(dna).await;
        assert!(actor_id.is_ok());
    }
}
