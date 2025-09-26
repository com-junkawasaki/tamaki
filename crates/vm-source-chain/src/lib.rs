//! # VM Source Chain
//!
//! This crate implements the immutable ledger (source chain) for each actor.
//! The source chain is the actor's personal history, recording all state changes
//! and interactions in a verifiable, content-addressable format.
//!
//! The chain ensures:
//! - **Immutability**: Once an entry is added, it cannot be changed.
//! - **Verifiability**: Any actor can validate the chain's integrity.
//! - **Content-Addressability**: Each entry's ID is derived from its content.

use blake3;
use bs58;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use vm_types::{
    ActorId, EntryId, EntryPayload, SourceChainEntry, StateChange, Message, VmTime,
};

/// The source chain for a single actor.
///
/// This is an immutable append-only ledger that records the actor's entire history.
/// The chain starts with a "genesis" entry and grows as the actor interacts with the world.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SourceChain {
    /// The unique identifier of the actor this chain belongs to.
    pub actor_id: ActorId,
    /// The ordered list of entries in the chain.
    entries: Vec<SourceChainEntry>,
    /// Quick lookup map from EntryId to index in the entries vector.
    entry_index: HashMap<EntryId, usize>,
}

impl SourceChain {
    /// Creates a new source chain for an actor with a genesis entry.
    ///
    /// The genesis entry establishes the actor's initial state and identity.
    pub fn new(actor_id: ActorId, genesis_payload: EntryPayload) -> Self {
        let genesis_entry = SourceChainEntry {
            entry_id: calculate_genesis_entry_id(&genesis_payload),
            previous_entry_id: None,
            timestamp_ns: VmTime(0), // Genesis is at the dawn of time
            payload: genesis_payload,
        };

        let mut entry_index = HashMap::new();
        entry_index.insert(genesis_entry.entry_id.clone(), 0);

        SourceChain {
            actor_id,
            entries: vec![genesis_entry],
            entry_index,
        }
    }

    /// Returns the number of entries in the source chain.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Appends a new entry to the source chain.
    ///
    /// This is the only way to modify the chain. The new entry is linked
    /// to the previous entry via its hash.
    pub fn append_entry(&mut self, payload: EntryPayload, timestamp_ns: VmTime) {
        let previous_entry = self.entries.last().unwrap();
        let previous_entry_id = previous_entry.entry_id.clone();

        let entry_id = calculate_entry_id(&previous_entry_id, &payload, timestamp_ns);

        let new_entry = SourceChainEntry {
            entry_id: entry_id.clone(),
            previous_entry_id: Some(previous_entry_id),
            timestamp_ns,
            payload,
        };

        let new_index = self.entries.len();
        self.entries.push(new_entry);
        self.entry_index.insert(entry_id, new_index);
    }

    /// Retrieves an entry by its ID.
    pub fn get_entry(&self, entry_id: &EntryId) -> Option<&SourceChainEntry> {
        self.entry_index
            .get(entry_id)
            .and_then(|&index| self.entries.get(index))
    }

    /// Returns all entries in the chain in chronological order.
    pub fn all_entries(&self) -> &[SourceChainEntry] {
        &self.entries
    }

    /// Returns the latest entry in the chain.
    pub fn latest_entry(&self) -> &SourceChainEntry {
        self.entries.last().unwrap()
    }

    /// Verifies the integrity of the entire source chain.
    ///
    /// This checks that all entry IDs are correctly calculated and that
    /// the chain links are unbroken. Returns true if the chain is valid.
    pub fn verify_integrity(&self) -> bool {
        for (i, entry) in self.entries.iter().enumerate() {
            // Check genesis entry
            if i == 0 {
                if entry.previous_entry_id.is_some() {
                    return false; // Genesis should not have a previous entry
                }
                if entry.timestamp_ns.0 != 0 {
                    return false; // Genesis should have timestamp 0
                }
                let expected_id = calculate_genesis_entry_id(&entry.payload);
                if entry.entry_id != expected_id {
                    return false;
                }
            } else {
                // Check non-genesis entries
                let previous_entry = &self.entries[i - 1];
                let expected_id = calculate_entry_id(
                    &previous_entry.entry_id,
                    &entry.payload,
                    entry.timestamp_ns,
                );
                if entry.entry_id != expected_id {
                    return false;
                }
                if entry.previous_entry_id.as_ref() != Some(&previous_entry.entry_id) {
                    return false;
                }
            }
        }
        true
    }

    /// Calculates the actor's ID from the genesis entry.
    ///
    /// The actor ID is the Base58-encoded hash of the genesis entry.
    pub fn calculate_actor_id(&self) -> ActorId {
        let genesis_entry = &self.entries[0];
        let hash = blake3::hash(&serde_json::to_vec(genesis_entry).unwrap());
        ActorId(bs58::encode(hash.as_bytes()).into_string())
    }

    /// Replays the source chain to reconstruct the actor's current state.
    ///
    /// This applies all state changes in order to build the current state.
    /// Note: This is a simplified version; a full implementation would need
    /// to handle different types of state changes appropriately.
    pub fn replay_state(&self) -> serde_json::Value {
        let mut state = serde_json::json!({}); // Start with empty state

        for entry in &self.entries {
            if let EntryPayload::StateChangeEvent(state_change) = &entry.payload {
                // In a real implementation, you'd have a proper state merge logic
                // For now, we'll just accumulate changes in a simple way
                if let Some(obj) = state.as_object_mut() {
                    obj.insert(
                        state_change.description.clone(),
                        state_change.state_diff.clone(),
                    );
                }
            }
        }

        state
    }
}

/// Calculates the ID for a genesis entry.
///
/// Genesis entries don't have a previous entry, so the ID is just the hash
/// of the payload.
fn calculate_genesis_entry_id(payload: &EntryPayload) -> EntryId {
    let payload_bytes = serde_json::to_vec(payload).unwrap();
    let hash = blake3::hash(&payload_bytes);
    EntryId(bs58::encode(hash.as_bytes()).into_string())
}

/// Calculates the ID for a regular entry.
///
/// The entry ID is the hash of (previous_entry_id + payload + timestamp).
fn calculate_entry_id(
    previous_entry_id: &EntryId,
    payload: &EntryPayload,
    timestamp_ns: VmTime,
) -> EntryId {
    let mut hasher = blake3::Hasher::new();
    hasher.update(previous_entry_id.0.as_bytes());
    hasher.update(&serde_json::to_vec(payload).unwrap());
    hasher.update(&timestamp_ns.0.to_le_bytes());
    let hash = hasher.finalize();
    EntryId(bs58::encode(hash.as_bytes()).into_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use vm_types::{Message, MessageBody};

    #[test]
    fn test_source_chain_creation() {
        let actor_id = ActorId("test_actor".to_string());
        let genesis_payload = EntryPayload::StateChangeEvent(StateChange {
            description: "genesis".to_string(),
            state_diff: serde_json::json!({"energy": 100}),
        });

        let chain = SourceChain::new(actor_id.clone(), genesis_payload);

        assert_eq!(chain.entries.len(), 1);
        assert_eq!(chain.actor_id, actor_id);
        assert!(chain.verify_integrity());
    }

    #[test]
    fn test_append_entry() {
        let actor_id = ActorId("test_actor".to_string());
        let genesis_payload = EntryPayload::StateChangeEvent(StateChange {
            description: "genesis".to_string(),
            state_diff: serde_json::json!({"energy": 100}),
        });

        let mut chain = SourceChain::new(actor_id, genesis_payload);

        let message = Message {
            from: ActorId("sender".to_string()),
            to: ActorId("receiver".to_string()),
            body: MessageBody::Request {
                action: "ping".to_string(),
                params: vec![],
            },
        };

        chain.append_entry(EntryPayload::MessageSent(message), VmTime(123456789));

        assert_eq!(chain.entries.len(), 2);
        assert!(chain.verify_integrity());
    }

    #[test]
    fn test_chain_integrity_verification() {
        let actor_id = ActorId("test_actor".to_string());
        let genesis_payload = EntryPayload::StateChangeEvent(StateChange {
            description: "genesis".to_string(),
            state_diff: serde_json::json!({"energy": 100}),
        });

        let mut chain = SourceChain::new(actor_id, genesis_payload);

        // Add a valid entry
        chain.append_entry(
            EntryPayload::StateChangeEvent(StateChange {
                description: "energy_update".to_string(),
                state_diff: serde_json::json!({"energy": 90}),
            }),
            VmTime(1000),
        );

        assert!(chain.verify_integrity());

        // Tamper with an entry (this would normally be prevented by immutability)
        if let Some(entry) = chain.entries.get_mut(1) {
            entry.timestamp_ns = VmTime(9999); // Change timestamp
        }

        assert!(!chain.verify_integrity());
    }

    #[test]
    fn test_calculate_actor_id() {
        let actor_id = ActorId("test_actor".to_string());
        let genesis_payload = EntryPayload::StateChangeEvent(StateChange {
            description: "genesis".to_string(),
            state_diff: serde_json::json!({"energy": 100}),
        });

        let chain = SourceChain::new(actor_id, genesis_payload);

        let calculated_id = chain.calculate_actor_id();
        // The calculated ID should be deterministic and based on the genesis entry
        assert!(!calculated_id.0.is_empty());
    }
}
