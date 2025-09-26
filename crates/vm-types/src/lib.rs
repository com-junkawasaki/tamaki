//! # VM Types
//!
//! This crate defines the core data types that are shared across the entire
//! Autopoietic VM ecosystem. These types form the fundamental vocabulary for
//! actors, messages, and the laws of the digital universe.

use aes_gcm::{Aes256Gcm, Key, Nonce, KeyInit};
use aes_gcm::aead::Aead;
use rand::RngCore;
use serde::{Deserialize, Serialize};
use std::convert::TryInto;

// --- Foundational Identifiers ---

/// A unique, content-addressable identifier for any actor in the VM.
///
/// This is typically the Blake3 hash of the actor's genesis source chain entry,
/// ensuring that every actor has a deterministic and verifiable ID from its birth.
/// It is represented as a Base58-encoded string for readability.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ActorId(pub String);

/// A content-addressable identifier for a specific entry in an actor's source chain.
///
/// Calculated as `blake3(previous_entry_hash + current_entry_data)`.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct EntryId(pub String);

/// An encryption key used by an actor to protect its private data.
///
/// Each actor has its own unique encryption key, derived from its genesis
/// entry. This ensures that only the actor itself can decrypt its private data.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ActorEncryptionKey(pub [u8; 32]);

impl ActorEncryptionKey {
    /// Generates a new random encryption key.
    pub fn generate() -> Self {
        let mut key = [0u8; 32];
        rand::thread_rng().fill_bytes(&mut key);
        ActorEncryptionKey(key)
    }

    /// Derives an encryption key from an actor's ID.
    ///
    /// This creates a deterministic key from the actor ID, ensuring
    /// that the same actor always uses the same key.
    pub fn from_actor_id(actor_id: &ActorId) -> Self {
        let hash = blake3::hash(actor_id.0.as_bytes());
        let key_bytes: [u8; 32] = hash.as_bytes()[..32].try_into().unwrap();
        ActorEncryptionKey(key_bytes)
    }

    /// Encrypts data using this key.
    pub fn encrypt(&self, data: &[u8]) -> Result<EncryptedData, String> {
        let key = Key::<Aes256Gcm>::from_slice(&self.0);
        let cipher = Aes256Gcm::new(key);
        let mut nonce_bytes = [0u8; 12];
        rand::thread_rng().fill_bytes(&mut nonce_bytes);
        let nonce = Nonce::from_slice(&nonce_bytes);

        let ciphertext = cipher.encrypt(nonce, data)
            .map_err(|e| format!("Encryption failed: {:?}", e))?;

        Ok(EncryptedData {
            nonce: nonce_bytes,
            ciphertext,
        })
    }

    /// Decrypts data using this key.
    pub fn decrypt(&self, encrypted_data: &EncryptedData) -> Result<Vec<u8>, String> {
        let key = Key::<Aes256Gcm>::from_slice(&self.0);
        let cipher = Aes256Gcm::new(key);
        let nonce = Nonce::from_slice(&encrypted_data.nonce);

        cipher.decrypt(nonce, encrypted_data.ciphertext.as_slice())
            .map_err(|e| format!("Decryption failed: {:?}", e))
    }
}

/// Encrypted data that can only be decrypted by the actor that owns the key.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EncryptedData {
    pub nonce: [u8; 12],
    pub ciphertext: Vec<u8>,
}


// --- Core Architectural Concepts ---

/// Represents the amount of energy an actor possesses or a process consumes.
///
/// Energy is the fundamental resource in the VM, governed by the Meta-DNA's
/// Law of Conservation of Energy. It is a discrete quantity.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, Default)]
pub struct Energy(pub u64);

/// Represents a fragment of an actor's mutable, genetic code.
///
/// The Actor-DNA is composed of these fragments, which define the actor's
/// unique behaviors and strategies. They can be code, configuration strings,
/// or any other data that the actor's runtime can interpret.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct DnaFragment(pub String);


// --- Well-becoming Principle Types ---

/// A composite score representing an actor's "Well-becoming" or process of development.
///
/// This score is calculated by a `PhiOracle` actor based on various metrics
/// and is central to the evolutionary pressures within the VM.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd, Serialize, Deserialize, Default)]
pub struct PhiScore(pub f64);

/// The individual metrics that contribute to the overall PhiScore.
///
/// These are collected from actors and the environment to provide a holistic
/// view of the system's health.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum PhiMetric {
    Efficiency(f64),    // e.g., energy consumed per task
    Resilience(f64),    // e.g., uptime or recovery speed
    Synergy(f64),       // e.g., positive-sum outcomes from interactions
    Evolvability(f64),  // e.g., rate of successful DNA modifications
    Integrity(f64),     // e.g., adherence to Meta-DNA
}

// --- Actor State and Communication ---

/// An entry in an actor's personal, immutable history ledger.
///
/// The source chain is the actor's source of truth, defining its identity
/// and state. Replaying these entries reconstructs the actor's current state.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourceChainEntry {
    pub entry_id: EntryId,
    pub previous_entry_id: Option<EntryId>,
    pub timestamp_ns: VmTime, // Unix timestamp in nanoseconds
    pub payload: EntryPayload,
}

/// The specific content of a `SourceChainEntry`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum EntryPayload {
    /// An event that represents a change to the actor's internal state.
    StateChangeEvent(StateChange),
    /// A record of a message sent to another actor.
    MessageSent(Message),
    /// A record of a message received from another actor.
    MessageReceived(Message),
}

// --- Time and Lifespan ---

/// Represents a point in time or a duration within the VM universe, measured in "ticks".
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, Default)]
pub struct VmTime(pub u128);

/// The number of nanoseconds in one standard "day" within the VM.
pub const NANOS_PER_DAY: u128 = 24 * 60 * 60 * 1_000_000_000;

/// The base lifespan of an actor, set to 1205 days.
pub const BASE_LIFESPAN_IN_DAYS: u128 = 1205;

/// The base lifespan of an actor, converted to nanoseconds.
pub const BASE_LIFESPAN_IN_NANOS: u128 = BASE_LIFESPAN_IN_DAYS * NANOS_PER_DAY;


/// A message passed between actors.
///
/// Messages are the sole means of communication in the VM. They are immutable
/// and recorded on the source chains of both the sender and the receiver.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Message {
    pub from: ActorId,
    pub to: ActorId,
    pub body: MessageBody,
}

/// The content or "intent" of a message.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum MessageBody {
    /// A generic request to perform an action.
    Request { action: String, params: Vec<u8> },
    /// A response to a previous request.
    Response { result: Result<Vec<u8>, String> },
    /// A broadcast of information to any interested listeners.
    Gossip(Vec<u8>),
    /// A request for another actor's Actor-DNA for potential crossover/learning.
    DnaExchangeRequest,
    /// A response containing a fragment of the actor's DNA.
    DnaExchangeResponse(DnaFragment),
}

/// Represents a modification of an actor's internal state.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StateChange {
    pub description: String,
    // Using serde_json::Value for flexibility, allowing for structured state.
    pub state_diff: serde_json::Value,
}
