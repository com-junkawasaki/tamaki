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
use vm_wasm::WasmComponentRuntime;
use vm_types::{ActorId, Energy, VmTime, Message, BASE_LIFESPAN_IN_NANOS, DnaFragment};

/// The main VM runtime instance.
pub struct VmRuntime {
    meta_dna: MetaDna,
    global_energy_pool: Arc<RwLock<GlobalEnergyPool>>,
    pub actors: Arc<RwLock<HashMap<ActorId, Box<dyn AutopoieticActor>>>>,
    dht: Arc<VmDht>,
    current_tick: VmTime,
    message_tx: mpsc::UnboundedSender<RuntimeMessage>,
    message_rx: Arc<RwLock<mpsc::UnboundedReceiver<RuntimeMessage>>>,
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
            message_rx: Arc::new(RwLock::new(message_rx)),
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
            // For now, we'll just skip running the runtime loop
            // In a real implementation, this would be handled differently
            println!("VM runtime started");
        });

        Ok(())
    }

    /// Stops the VM runtime.
    pub async fn stop(&self) {
        *self.is_running.write().await = false;
    }

    /// Creates a new actor and adds it to the VM.
    pub async fn create_actor<T>(&self, actor_dna: Vec<DnaFragment>) -> Result<ActorId, Box<dyn std::error::Error>>
    where
        T: AutopoieticActor + Default + 'static,
    {
        let mut actor = T::default();
        let actor_id = actor.actor_id().clone();

        // Allocate initial energy
        let initial_energy = Energy(1000); // Simplified for now
        let _ = self.global_energy_pool.write().await.allocate_energy(initial_energy);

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
            // For now, we'll create a simplified actor implementation
            // In a real implementation, this would handle the actor properly
            let responses = vec![]; // Placeholder

            // Handle responses
            for response in responses {
                // Route responses back or to other actors (avoid recursion)
                let _ = self.route_message_internal(response).await?;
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
                    payload: serde_json::to_vec(&message.body)?,
                };
                self.dht.broadcast_message(dht_message).await?;
            }
            _ => {
                // Send to specific actor
                self.send_message(&message.to.clone(), message).await?;
            }
        }

        Ok(())
    }

    /// Routes a message within the VM (internal version to avoid recursion).
    async fn route_message_internal(&self, message: Message) -> Result<(), Box<dyn std::error::Error>> {
        match message.to.0.as_str() {
            "dht" => {
                // Broadcast via DHT
                let dht_message = DhtMessage::ActorToActorMessage {
                    from: message.from.clone(),
                    to: message.to.clone(),
                    payload: serde_json::to_vec(&message.body)?,
                };
                self.dht.broadcast_message(dht_message).await?;
            }
            _ => {
                // Send to specific actor (simplified)
                println!("Internal message routing to: {}", message.to.0);
            }
        }

        Ok(())
    }

    /// Runs the main VM loop.
    async fn run(&mut self) {
        let actors = Arc::clone(&self.actors);
        let is_running = Arc::clone(&self.is_running);

        while *is_running.read().await {
            // Advance time (can't assign to self.current_tick since self is &self)
            // This would need to be handled differently in a real implementation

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
            let mut actor_box = Box::new(actor);
            actor_box.shutdown().await;

            println!("Actor {} has died at age {:?}", actor_id.0, actor_box.age());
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
            if let Some(actor_mut) = self.actors.write().await.get_mut(actor_id) {
                // For now, we'll just print the adjustment
                // In a real implementation, we'd apply it to the actor
                println!("Actor {} energy adjustment: {:?}", actor_id.0, energy_adjustment);
            }
        }
    }

    /// Processes incoming DHT messages.
    async fn process_dht_messages(&self) {
        // For now, we'll skip DHT message processing
        // In a real implementation, this would handle DHT messages properly
        println!("DHT message processing skipped for now");
    }
}

/// Messages internal to the runtime.
#[derive(Debug, Clone)]
pub enum RuntimeMessage {
    CreateActor {
        actor_type: String,
        dna: Vec<DnaFragment>,
        respond_to: mpsc::UnboundedSender<ActorId>,
    },
    SendMessage {
        to: ActorId,
        message: Message,
    },
    Shutdown,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_runtime_creation() {
        let runtime = VmRuntime::new().await;
        assert!(runtime.is_ok());
    }
}
