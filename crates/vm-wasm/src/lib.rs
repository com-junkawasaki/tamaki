//! # VM WASM Component System
//!
//! This crate implements a WASM component system with wrpc (WebAssembly Remote Procedure Call)
//! for actor-to-actor communication in the Autopoietic VM. It provides a secure, efficient,
//! and standardized way for actors to communicate across different execution environments.
//!
//! Key components:
//! - **WASM Component Runtime**: Based on Wasmtime for secure WASM execution
//! - **WRPC Protocol**: WebAssembly Remote Procedure Call for inter-actor communication
//! - **Actor Interface**: Standardized interface for WASM-based actors
//! - **Message Router**: Routes messages between WASM components and native actors

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::{RwLock, mpsc};
use wasmtime::{Engine, Instance, Module, Store, Linker, Val};
use wasmtime_wasi::{WasiCtx, WasiView, WasiCtxBuilder};
use anyhow::{Result, anyhow};
use uuid::Uuid;
use bytes::Bytes;

use vm_types::{ActorId, VmTime, PhiScore, Energy, Message, MessageBody, DnaFragment, EncryptedData, ActorEncryptionKey};
use vm_actor::AutopoieticActor;
use vm_source_chain::SourceChain;

/// State for WASM component execution
#[derive(Debug)]
pub struct WasmComponentState {
    wasi_ctx: Option<WasiCtx>,
    actor_id: ActorId,
    capabilities: Vec<String>,
}

impl WasiView for WasmComponentState {
    fn ctx(&mut self) -> &mut WasiCtx {
        self.wasi_ctx.as_mut().unwrap()
    }

    fn ctx_mut(&mut self) -> &mut WasiCtx {
        self.wasi_ctx.as_mut().unwrap()
    }
}

/// WASM Component Runtime for executing actor components.
pub struct WasmComponentRuntime {
    engine: Engine,
    instances: Arc<RwLock<HashMap<ActorId, WasmComponentInstance>>>,
    message_tx: mpsc::UnboundedSender<WasmMessage>,
    message_rx: Arc<tokio::sync::Mutex<mpsc::UnboundedReceiver<WasmMessage>>>,
}

impl WasmComponentRuntime {
    /// Create a new WASM component runtime
    pub fn new() -> Result<Self> {
        let (tx, rx) = mpsc::unbounded_channel();

        // Create Wasmtime engine with component model support
        let engine = Engine::new(wasmtime::Config::new())?;

        Ok(WasmComponentRuntime {
            engine,
            instances: Arc::new(RwLock::new(HashMap::new())),
            message_tx: tx,
            message_rx: Arc::new(tokio::sync::Mutex::new(rx)),
        })
    }

    /// Spawn a new WASM component
    pub async fn spawn_component(&self, actor_id: ActorId, wasm_bytes: Vec<u8>) -> Result<()> {
        // Compile the WASM module
        let module = Module::from_binary(&self.engine, &wasm_bytes)
            .map_err(|e| anyhow!("Failed to compile WASM module: {}", e))?;

        // Create WASM component state
        let wasi_ctx = WasiCtxBuilder::new()
            .inherit_stdio()
            .inherit_env()
            .build();

        let state = WasmComponentState {
            wasi_ctx: Some(wasi_ctx),
            actor_id: actor_id.clone(),
            capabilities: vec!["wasm".to_string(), "wrpc".to_string()],
        };

        // Create store with state
        let mut store = Store::new(&self.engine, state);

        // Setup WASI linker (using latest API)
        let mut linker = Linker::new(&self.engine);

        // Add WASI context to linker using the new API
        wasmtime_wasi::add_to_linker_async(&mut linker)?;

        // Create component instance
        let instance = linker.instantiate_async(&mut store, &module).await
            .map_err(|e| anyhow!("Failed to instantiate WASM component: {}", e))?;

        // Store the instance
        let component_instance = WasmComponentInstance {
            actor_id,
            instance,
            store: Arc::new(RwLock::new(store)),
        };

        self.instances.write().await.insert(component_instance.actor_id.clone(), component_instance);
        Ok(())
    }

    /// Send a message to a WASM component
    pub async fn send_message(&self, to: ActorId, message: Message) -> Result<()> {
        if let Some(instance) = self.instances.read().await.get(&to) {
            // Serialize message to WASM-compatible format
            let message_bytes = serde_json::to_vec(&message)
                .map_err(|e| anyhow!("Failed to serialize message: {}", e))?;

            // Call WASM component's message handler
            let mut store = instance.store.write().await;
            // TODO: Call the actual WASM function that handles messages
            // For now, just log the message
            println!("WASM component {} received message: {:?}", to.0, message);
            Ok(())
        } else {
            Err(anyhow!("WASM component {} not found", to.0))
        }
    }
}

/// WASM Component Instance
pub struct WasmComponentInstance {
    pub actor_id: ActorId,
    pub instance: Instance,
    pub store: Arc<RwLock<Store<WasmComponentState>>>,
    pub capabilities: Vec<String>,
}

impl WasmComponentInstance {
    /// Create a new WASM component instance
    pub fn new(actor_id: ActorId, instance: Instance, store: Arc<RwLock<Store<WasmComponentState>>>) -> Self {
        WasmComponentInstance {
            actor_id,
            instance,
            store,
            capabilities: vec!["wasm".to_string(), "wrpc".to_string()],
        }
    }
}

/// WASM Message (placeholder)
#[derive(Debug, Clone)]
pub struct WasmMessage {
    pub from: ActorId,
    pub to: ActorId,
    pub payload: Vec<u8>,
}

/// WASM Actor implementing AutopoieticActor trait
pub struct WasmActor {
    pub actor_id: ActorId,
    pub capabilities: Vec<String>,
    pub birth_tick: VmTime,
    pub lifespan_ticks: VmTime,
    pub runtime: Option<Arc<WasmComponentRuntime>>, // Reference to WASM runtime for component execution
}

impl WasmActor {
    /// Create a new WASM actor
    pub fn new(actor_id: ActorId) -> Self {
        let now = VmTime(std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos());

        WasmActor {
            actor_id,
            capabilities: vec!["wasm".to_string(), "wrpc".to_string()],
            birth_tick: now,
            lifespan_ticks: VmTime(1205 * 24 * 60 * 60 * 1_000_000_000), // 1205 days in nanoseconds
            runtime: None, // Runtime will be set when actor is spawned
        }
    }

    /// Create a new WASM actor with runtime reference
    pub fn new_with_runtime(actor_id: ActorId, runtime: Arc<WasmComponentRuntime>) -> Self {
        let now = VmTime(std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos());

        WasmActor {
            actor_id,
            capabilities: vec!["wasm".to_string(), "wrpc".to_string()],
            birth_tick: now,
            lifespan_ticks: VmTime(1205 * 24 * 60 * 60 * 1_000_000_000), // 1205 days in nanoseconds
            runtime: Some(runtime),
        }
    }
}

#[async_trait]
impl AutopoieticActor for WasmActor {
    fn actor_id(&self) -> &ActorId {
        &self.actor_id
    }

    fn get_current_state(&self) -> serde_json::Value {
        serde_json::json!({
            "actor_id": self.actor_id.0,
            "capabilities": self.capabilities,
            "type": "wasm_actor",
            "runtime_attached": self.runtime.is_some(),
            "has_wasm_component": self.runtime.as_ref().map_or(false, |rt| {
                // Check if this actor has a WASM component instance
                // This would be implemented based on the runtime's instance registry
                false // Placeholder for now
            })
        })
    }

    fn get_actor_dna(&self) -> Vec<DnaFragment> {
        vec![
            DnaFragment("type:wasm".to_string()),
            DnaFragment("protocol:wrpc".to_string()),
            DnaFragment(format!("capabilities:{}", self.capabilities.join(","))),
        ]
    }

    async fn handle_message(&mut self, message: Message) -> Vec<Message> {
        if let Some(runtime) = &self.runtime {
            // Try to send message to WASM component if it exists
            if let Err(e) = runtime.send_message(self.actor_id.clone(), message.clone()).await {
                println!("Failed to send message to WASM component: {}", e);
            }
        }

        // WASM actors can respond to messages, but for now return empty vector
        // TODO: Implement actual WASM component message handling
        vec![]
    }

    async fn evolve_dna(&mut self, _current_phi: PhiScore) -> bool {
        // WASM actors don't evolve yet
        false
    }

    fn calculate_phi(&self) -> PhiScore {
        // WASM actors have medium phi due to placeholder status
        PhiScore(0.5)
    }

    fn get_energy(&self) -> Energy {
        Energy(500) // WASM actors use moderate energy
    }

    fn consume_energy(&mut self, _amount: Energy) -> bool {
        true
    }

    fn add_energy(&mut self, _amount: Energy) {
        // Placeholder implementation
    }

    async fn shutdown(&mut self) {
        println!("WASM actor {} shutting down (placeholder)", self.actor_id.0);
    }

    fn source_chain(&self) -> &SourceChain {
        // Return a placeholder source chain - can't use static due to constructor requirements
        todo!("WASM source chain not implemented yet")
    }

    fn encryption_key(&self) -> &ActorEncryptionKey {
        // Placeholder implementation
        static DUMMY_KEY: ActorEncryptionKey = ActorEncryptionKey([0u8; 32]);
        &DUMMY_KEY
    }

    async fn handle_data_request(&mut self, _requester: &ActorId, _request_type: &str) -> Option<EncryptedData> {
        None
    }

    async fn process_encrypted_data(&mut self, _sender: &ActorId, _encrypted_data: &EncryptedData) -> Result<Vec<u8>, String> {
        Err("WASM functionality temporarily disabled".to_string())
    }

    fn age(&self) -> VmTime {
        let now = VmTime(std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos());
        VmTime(now.0.saturating_sub(self.birth_tick.0))
    }

    fn lifespan(&self) -> VmTime {
        self.lifespan_ticks
    }
}