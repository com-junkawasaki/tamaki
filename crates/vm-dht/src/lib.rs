//! # VM DHT (Distributed Hash Table)
//!
//! This crate implements the distributed hash table and P2P networking layer
//! for the Autopoietic VM. It enables actors to discover each other, share
//! public information, and exchange messages in a decentralized manner.
//!
//! The DHT provides:
//! - Actor discovery through content-addressable keys
//! - PubSub messaging for actor-to-actor communication
//! - Public state sharing with peer validation
//! - Network topology management

use async_trait::async_trait;
use libp2p::{
    kad::{Kademlia, KademliaEvent, QueryResult},
    gossipsub::{Gossipsub, GossipsubEvent, MessageAuthenticity, ValidationMode, MessageId, Message},
    identity::Keypair,
    swarm::{NetworkBehaviour, SwarmEvent, Swarm},
    core::upgrade,
    noise,
    tcp,
    yamux,
    PeerId, Transport,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::{mpsc, RwLock};
use vm_types::{ActorId, VmTime};

/// The main DHT network instance.
pub struct VmDht {
    swarm: Arc<RwLock<Swarm<DhtBehaviour>>>,
    actor_registry: Arc<RwLock<HashMap<ActorId, ActorInfo>>>,
    message_tx: mpsc::UnboundedSender<DhtMessage>,
    message_rx: mpsc::UnboundedReceiver<DhtMessage>,
}

impl VmDht {
    /// Creates a new DHT instance.
    pub async fn new() -> Result<Self, Box<dyn std::error::Error>> {
        // Generate a new keypair for this DHT node
        let keypair = Keypair::generate_ed25519();

        // Create a transport
        let transport = tcp::tokio::Transport::new(tcp::Config::default())
            .upgrade(upgrade::Version::V1)
            .authenticate(noise::Config::new(&keypair)?)
            .multiplex(yamux::Config::default())
            .boxed();

        // Create a Kademlia DHT
        let kademlia = Kademlia::new(keypair.public().to_peer_id(), Default::default());

        // Create a Gossipsub
        let gossipsub_config = gossipsub::ConfigBuilder::default()
            .validation_mode(ValidationMode::Strict)
            .build()
            .map_err(|e| format!("Failed to build gossipsub config: {:?}", e))?;

        let mut gossipsub = Gossipsub::new(MessageAuthenticity::Signed(keypair.clone()), gossipsub_config)
            .map_err(|e| format!("Failed to create gossipsub: {:?}", e))?;

        // Subscribe to our message topic
        gossipsub.subscribe(&message_topic())
            .map_err(|e| format!("Failed to subscribe to topic: {:?}", e))?;

        // Create the combined network behaviour
        let behaviour = DhtBehaviour {
            kademlia,
            gossipsub,
        };

        // Create the swarm
        let mut swarm = Swarm::new(transport, behaviour, keypair.public().to_peer_id());

        // Listen on a random port
        swarm.listen_on("/ip4/0.0.0.0/tcp/0".parse()?)?;

        let (message_tx, message_rx) = mpsc::unbounded_channel();

        Ok(VmDht {
            swarm: Arc::new(RwLock::new(swarm)),
            actor_registry: Arc::new(RwLock::new(HashMap::new())),
            message_tx,
            message_rx,
        })
    }

    /// Starts the DHT network in the background.
    pub async fn start(&self) -> Result<(), Box<dyn std::error::Error>> {
        let swarm = Arc::clone(&self.swarm);
        let message_tx = self.message_tx.clone();
        let actor_registry = Arc::clone(&self.actor_registry);

        tokio::spawn(async move {
            loop {
                match swarm.write().await.next().await {
                    Some(SwarmEvent::Behaviour(DhtBehaviourEvent::Gossipsub(GossipsubEvent::Message {
                        propagation_source,
                        message_id: _,
                        message,
                    }))) => {
                        if let Ok(dht_message) = serde_json::from_slice::<DhtMessage>(&message.data) {
                            let _ = message_tx.send(dht_message);
                        }
                    }
                    Some(SwarmEvent::Behaviour(DhtBehaviourEvent::Kademlia(KademliaEvent::OutboundQueryProgressed {
                        result: QueryResult::GetClosestPeers(Ok(closest_peers)),
                        ..
                    }))) => {
                        // Handle peer discovery
                        println!("Discovered {} peers", closest_peers.peers.len());
                    }
                    _ => {}
                }
            }
        });

        Ok(())
    }

    /// Registers an actor with the DHT network.
    ///
    /// This publishes the actor's public information so other actors can discover it.
    pub async fn register_actor(&self, actor_info: ActorInfo) -> Result<(), Box<dyn std::error::Error>> {
        let key = format!("actor:{}", actor_info.actor_id.0);
        let value = serde_json::to_vec(&actor_info)?;

        // Store in Kademlia DHT
        self.swarm.read().await.behaviour_mut().kademlia.put_record(
            libp2p::kad::Record::new(key.into_bytes(), value),
            libp2p::kad::Quorum::One,
        )?;

        // Update local registry
        self.actor_registry.write().await.insert(actor_info.actor_id.clone(), actor_info);

        Ok(())
    }

    /// Finds an actor by ID using the DHT.
    pub async fn find_actor(&self, actor_id: &ActorId) -> Option<ActorInfo> {
        let key = format!("actor:{}", actor_id.0);

        match self.swarm.read().await.behaviour_mut().kademlia.get_record(&key.into_bytes()).await {
            Ok(record) => {
                serde_json::from_slice(&record.record.value).ok()
            }
            Err(_) => None,
        }
    }

    /// Broadcasts a message to all connected peers.
    pub async fn broadcast_message(&self, message: DhtMessage) -> Result<(), Box<dyn std::error::Error>> {
        let data = serde_json::to_vec(&message)?;
        let topic = message_topic();

        self.swarm.read().await.behaviour_mut().gossipsub.publish(topic, data)?;

        Ok(())
    }

    /// Sends a direct message to a specific actor.
    pub async fn send_direct_message(&self, target_actor: &ActorId, message: DhtMessage) -> Result<(), Box<dyn std::error::Error>> {
        // For now, broadcast and let the target handle it
        // In a more sophisticated implementation, we would use peer-to-peer direct messaging
        self.broadcast_message(message).await
    }

    /// Returns a receiver for incoming DHT messages.
    pub fn message_receiver(&self) -> mpsc::UnboundedReceiver<DhtMessage> {
        self.message_rx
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

/// The combined network behaviour for the DHT.
#[derive(NetworkBehaviour)]
pub struct DhtBehaviour {
    pub kademlia: Kademlia<libp2p::kad::store::MemoryStore>,
    pub gossipsub: Gossipsub,
}

impl NetworkBehaviour for DhtBehaviour {
    type ConnectionHandler = <DhtBehaviour as NetworkBehaviour>::GeneratedConnectionHandler;
    type ToSwarm = DhtBehaviourEvent;

    fn handle_established_inbound_connection(
        &mut self,
        connection_id: libp2p::swarm::ConnectionId,
        peer: PeerId,
        local_addr: &libp2p::core::Multiaddr,
        remote_addr: &libp2p::core::Multiaddr,
    ) -> Result<libp2p::swarm::THandler<Self>, libp2p::swarm::ConnectionError> {
        // Accept all inbound connections
        Ok(Default::default())
    }

    fn handle_established_outbound_connection(
        &mut self,
        connection_id: libp2p::swarm::ConnectionId,
        peer: PeerId,
        addr: &libp2p::core::Multiaddr,
        role_override: libp2p::core::Endpoint,
    ) -> Result<libp2p::swarm::THandler<Self>, libp2p::swarm::ConnectionError> {
        Ok(Default::default())
    }

    fn on_swarm_event(&mut self, event: libp2p::swarm::FromSwarm) {
        // Handle swarm events if needed
    }

    fn on_connection_handler_event(
        &mut self,
        peer_id: PeerId,
        connection_id: libp2p::swarm::ConnectionId,
        event: libp2p::swarm::THandlerOutEvent<Self>,
    ) {
        // Handle connection handler events if needed
    }

    fn poll(
        &mut self,
        cx: &mut std::task::Context<'_>,
        params: &mut impl libp2p::swarm::PollParameters,
    ) -> std::task::Poll<
        libp2p::swarm::NetworkBehaviourAction<
            Self::ToSwarm,
            libp2p::swarm::THandlerInEvent<Self>,
        >,
    > {
        std::task::Poll::Pending
    }
}

/// Custom event type for the DHT behaviour.
#[derive(Debug)]
pub enum DhtBehaviourEvent {
    Kademlia(KademliaEvent),
    Gossipsub(GossipsubEvent),
}

impl From<KademliaEvent> for DhtBehaviourEvent {
    fn from(event: KademliaEvent) -> Self {
        DhtBehaviourEvent::Kademlia(event)
    }
}

impl From<GossipsubEvent> for DhtBehaviourEvent {
    fn from(event: GossipsubEvent) -> Self {
        DhtBehaviourEvent::Gossipsub(event)
    }
}

/// Returns the gossipsub topic for VM messages.
fn message_topic() -> libp2p::gossipsub::IdentTopic {
    libp2p::gossipsub::IdentTopic::new("vm-messages")
}

/// Gossipsub configuration for the VM DHT.
mod gossipsub {
    use libp2p::gossipsub::{ConfigBuilder, ValidationMode};

    pub fn config() -> libp2p::gossipsub::Config {
        ConfigBuilder::default()
            .validation_mode(ValidationMode::Strict)
            .build()
            .expect("Valid config")
    }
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
            network_address: "/ip4/127.0.0.1/tcp/8080".to_string(),
        };

        let result = dht.register_actor(actor_info).await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_message_serialization() {
        let message = DhtMessage::ActorAnnouncement(ActorInfo {
            actor_id: vm_types::ActorId("test".to_string()),
            public_state: serde_json::json!({}),
            last_seen: VmTime(0),
            peer_id: "peer".to_string(),
            network_address: "addr".to_string(),
        });

        let serialized = serde_json::to_vec(&message).unwrap();
        let deserialized: DhtMessage = serde_json::from_slice(&serialized).unwrap();

        assert!(matches!(deserialized, DhtMessage::ActorAnnouncement(_)));
    }
}
