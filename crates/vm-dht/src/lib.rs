//! # VM DHT (Distributed Hash Table)
//!
//! This crate implements a simplified distributed hash table for the Autopoietic VM.
//! It enables actors to discover each other and exchange messages.
//!
//! For now, this is a simplified implementation that can be extended with
//! full P2P networking (libp2p) in the future.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::{mpsc, RwLock};
use vm_types::{ActorId, VmTime};

/// The main DHT network instance.
///
/// For now, this is a simplified in-memory implementation.
/// In the future, this will be replaced with full P2P networking.
pub struct VmDht {
    actor_registry: Arc<RwLock<HashMap<ActorId, ActorInfo>>>,
    message_tx: mpsc::UnboundedSender<DhtMessage>,
    message_rx: mpsc::UnboundedReceiver<DhtMessage>,
}

impl VmDht {
    /// Creates a new DHT instance.
    pub async fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let (message_tx, message_rx) = mpsc::unbounded_channel();

        Ok(VmDht {
            actor_registry: Arc::new(RwLock::new(HashMap::new())),
            message_tx,
            message_rx,
        })
    }

    /// Starts the DHT network in the background.
    ///
    /// For now, this is a no-op since we're using in-memory messaging.
    pub async fn start(&self) -> Result<(), Box<dyn std::error::Error>> {
        // In a full P2P implementation, this would start the network event loop
        Ok(())
    }

    /// Registers an actor with the DHT network.
    ///
    /// This stores the actor's public information in the local registry.
    pub async fn register_actor(&self, actor_info: ActorInfo) -> Result<(), Box<dyn std::error::Error>> {
        self.actor_registry.write().await.insert(actor_info.actor_id.clone(), actor_info);
        Ok(())
    }

    /// Finds an actor by ID using the DHT.
    pub async fn find_actor(&self, actor_id: &ActorId) -> Option<ActorInfo> {
        self.actor_registry.read().await.get(actor_id).cloned()
    }

    /// Broadcasts a message to all registered actors.
    ///
    /// In a real implementation, this would send to all connected peers.
    pub async fn broadcast_message(&self, message: DhtMessage) -> Result<(), Box<dyn std::error::Error>> {
        // For now, just send to ourselves for testing
        let _ = self.message_tx.send(message);
        Ok(())
    }

    /// Sends a direct message to a specific actor.
    ///
    /// In this simplified implementation, messages are just queued locally.
    pub async fn send_direct_message(&self, _target_actor: &ActorId, message: DhtMessage) -> Result<(), Box<dyn std::error::Error>> {
        let _ = self.message_tx.send(message);
        Ok(())
    }

    /// Returns a reference to the receiver for incoming DHT messages.
    pub fn message_receiver(&mut self) -> &mut mpsc::UnboundedReceiver<DhtMessage> {
        &mut self.message_rx
    }
}

/// Information about an actor that is publicly shared on the DHT.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActorInfo {
    pub actor_id: ActorId,
    pub public_state: serde_json::Value,
    pub last_seen: VmTime,
    pub peer_id: String, // libp2p PeerId
    pub network_address: String,
}

/// Messages that can be sent over the DHT.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum DhtMessage {
    /// An actor announcing its presence
    ActorAnnouncement(ActorInfo),
    /// A request for an actor's information
    ActorQuery(ActorId),
    /// A response containing actor information
    ActorResponse(Option<ActorInfo>),
    /// A message from one actor to another
    ActorToActorMessage {
        from: ActorId,
        to: ActorId,
        payload: Vec<u8>,
    },
    /// A broadcast of public state changes
    StateUpdate {
        actor_id: ActorId,
        new_state: serde_json::Value,
    },
    /// A request for data from another actor
    DataRequest {
        requester: ActorId,
        request_type: String,
        target: ActorId,
    },
    /// A response containing requested data
    DataResponse {
        responder: ActorId,
        requester: ActorId,
        encrypted_data: Vec<u8>, // Encrypted for the requester
    },
}


#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_dht_creation() {
        let dht = VmDht::new().await;
        assert!(dht.is_ok());
    }

    #[tokio::test]
    async fn test_actor_registration() {
        let dht = VmDht::new().await.unwrap();

        let actor_info = ActorInfo {
            actor_id: vm_types::ActorId("test_actor".to_string()),
            public_state: serde_json::json!({"status": "active"}),
            last_seen: VmTime(1234567890000000000),
            peer_id: "test_peer_id".to_string(),
            network_address: "/ip4/127.0.0.0/tcp/8080".to_string(),
        };

        let result = dht.register_actor(actor_info).await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_actor_lookup() {
        let dht = VmDht::new().await.unwrap();

        let actor_id = vm_types::ActorId("test_actor".to_string());
        let actor_info = ActorInfo {
            actor_id: actor_id.clone(),
            public_state: serde_json::json!({"status": "active"}),
            last_seen: VmTime(1234567890000000000),
            peer_id: "test_peer_id".to_string(),
            network_address: "/ip4/127.0.0.0/tcp/8080".to_string(),
        };

        dht.register_actor(actor_info).await.unwrap();

        let found = dht.find_actor(&actor_id).await;
        assert!(found.is_some());
        assert_eq!(found.unwrap().actor_id, actor_id);
    }

    #[tokio::test]
    async fn test_message_broadcast() {
        let dht = VmDht::new().await.unwrap();

        let message = DhtMessage::ActorAnnouncement(ActorInfo {
            actor_id: vm_types::ActorId("test".to_string()),
            public_state: serde_json::json!({}),
            last_seen: VmTime(0),
            peer_id: "peer".to_string(),
            network_address: "addr".to_string(),
        });

        let result = dht.broadcast_message(message).await;
        assert!(result.is_ok());
    }
}
