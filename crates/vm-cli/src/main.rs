//! # VM CLI
//!
//! Command-line interface for the Autopoietic VM. This tool allows users to
//! create VM instances, spawn actors, monitor the universe's Well-being,
//! and interact with the digital ecosystem.

use clap::{Parser, Subcommand};
use std::sync::Arc;
use tokio::sync::RwLock;

// Use the new actor crates
use actors_core::{ActorRegistryImpl, SharedActorRegistry, ActorConfig};
use actors_interfaces::AutopoieticActor;
use actors_base_actor::BaseActor;
use actors_immune_actor::ImmuneActor;
use actors_phi_oracle_actor::PhiOracleActor;

use axum::{
    routing::get,
    Json, Router, extract::State, http::Method,
};
use tower_http::cors::{CorsLayer, Any};
use std::net::SocketAddr;

#[macro_use]
extern crate lazy_static;

lazy_static! {
    static ref REGISTRY: SharedActorRegistry = Arc::new(ActorRegistryImpl::new());
}

#[derive(Parser)]
#[command(name = "vm-cli")]
#[command(about = "CLI for interacting with the Actor VM", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    SpawnImmune,
    SpawnOracle,
    SpawnBase {
        count: Option<usize>,
    },
    ListActors,
    QueryState {
        actor_id: String,
    },
    StartSimulation {
        num_actors: usize,
        duration_secs: u64,
    },
}

#[tokio::main]
async fn main() {
        // Start the API server in a separate Tokio task
        tokio::spawn(async move {
            let app = Router::new()
                .route("/api/actors", get(list_actors_api))
                .route("/health", get(health_check_api))
                .layer(CorsLayer::new().allow_methods([Method::GET]).allow_origin(Any))
                .with_state(REGISTRY.clone());

        let addr = SocketAddr::from(([0, 0, 0, 0], 3000));
        println!("API server listening on {}", addr);
        let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
        axum::serve(listener, app).await.unwrap();
    });

    let cli = Cli::parse();

    match cli.command {
        Commands::SpawnImmune => {
            let actor = ImmuneActor::new(Default::default()).unwrap();
            println!("Spawning Immune Actor with ID: {}", actor.actor_id());
            REGISTRY.register_actor(Box::new(actor)).await.unwrap();
        }
        Commands::SpawnOracle => {
            let actor = PhiOracleActor::new(Default::default()).unwrap();
            println!("Spawning PhiOracle Actor with ID: {}", actor.actor_id());
            REGISTRY.register_actor(Box::new(actor)).await.unwrap();
        }
        Commands::SpawnBase { count } => {
            let num_to_spawn = count.unwrap_or(1);
            for _ in 0..num_to_spawn {
                let actor = BaseActor::new(vec![], Default::default()).unwrap();
                println!("Spawning Base Actor with ID: {}", actor.actor_id());
                REGISTRY.register_actor(Box::new(actor)).await.unwrap();
            }
        }
        Commands::ListActors => {
            let ids = REGISTRY.list_actor_ids().await;
            println!("Registered Actors ({}):", ids.len());
            for id in ids {
                println!("- {}", id);
            }
        }
        Commands::QueryState { actor_id } => {
            let actor_id = actors_interfaces::ActorId(actor_id);
            if let Some(actor_arc) = REGISTRY.get_actor(&actor_id).await {
                let actor = actor_arc.read().await;
                let state = actor.get_current_state();
                println!("{}", serde_json::to_string_pretty(&state).unwrap());
            } else {
                println!("Actor not found.");
            }
        }
        Commands::StartSimulation { num_actors, duration_secs } => {
            println!("Starting simulation with {} actors for {} seconds...", num_actors, duration_secs);
            
            // Spawn initial actors
            for _ in 0..num_actors {
                let mut actor = BaseActor::new(vec![], Default::default()).unwrap();
                actor.set_gnn_service_addr("gnn-service:8080");
                actor.set_teacher_service_addr("teacher-service:8081");
                println!("Spawning Base Actor with ID: {}", actor.actor_id());
                REGISTRY.register_actor(Box::new(actor)).await.unwrap();
            }

            let start_time = std::time::Instant::now();
            while start_time.elapsed().as_secs() < duration_secs {
                println!("\n--- Simulation Tick ---");
                let actor_ids = REGISTRY.list_actor_ids().await;
                let mut all_outgoing_messages = Vec::new();
                let mut oracle_id = None;

                // Identify the oracle and let other actors evolve
                for actor_id in &actor_ids {
                    if let Some(actor_arc) = REGISTRY.get_actor(actor_id).await {
                        let actor_state = actor_arc.read().await;
                        // A bit of a hack to identify the oracle. Proper type info would be better.
                        if actor_state.get_actor_dna().iter().any(|d| d.0 == "phi_oracle_dna") {
                           oracle_id = Some(actor_id.clone());
                           continue; // Oracle evolves after monitoring
                        }
                        drop(actor_state);

                        let mut actor = actor_arc.write().await;
                        let score = actor.calculate_well_becoming_score();
                        let outgoing = actor.evolve_dna(score).await;
                        if !outgoing.is_empty() {
                           println!("Actor {} produced {} outgoing messages.", actor_id, outgoing.len());
                        }
                        all_outgoing_messages.extend(outgoing);
                    }
                }

                // If an oracle exists, have it perform its monitoring cycle
                if let Some(id) = oracle_id {
                    if let Some(oracle_arc) = REGISTRY.get_actor(&id).await {
                       // We need to downcast the actor to call the specific method.
                       // This is complex. For now, we'll simulate this by having the oracle evolve,
                       // which should trigger its own gossip.
                       // A proper solution would involve message-based requests or trait objects with downcasting.
                       
                       // Let's find the oracle and have it evolve, which now generates gossip
                       println!("Oracle {} is performing its monitoring cycle.", id);
                       let mut oracle = oracle_arc.write().await;
                       let score = oracle.calculate_well_becoming_score();
                       let oracle_messages = oracle.evolve_dna(score).await;
                       all_outgoing_messages.extend(oracle_messages);
                    }
                }

                // Route all generated messages
                for message in all_outgoing_messages {
                    if message.to.0 == "broadcast" {
                        // Broadcast to all other actors
                        for recipient_id in &actor_ids {
                            if recipient_id != &message.from {
                                if let Some(recipient_arc) = REGISTRY.get_actor(recipient_id).await {
                                    let mut recipient = recipient_arc.write().await;
                                    recipient.handle_message(message.clone()).await;
                                }
                            }
                        }
                    } else {
                        // Direct message
                        if let Some(recipient_arc) = REGISTRY.get_actor(&message.to).await {
                            let mut recipient = recipient_arc.write().await;
                            recipient.handle_message(message).await;
                        }
                    }
                }
                tokio::time::sleep(std::time::Duration::from_secs(5)).await;
            }
            println!("\n--- Simulation Finished ---");
        }
    }
}

async fn list_actors_api(State(registry): State<SharedActorRegistry>) -> Json<serde_json::Value> {
    let ids = registry.list_actor_ids().await;
    let mut actors_data = vec![];

    for id in ids {
        if let Some(actor_arc) = registry.get_actor(&id).await {
            let actor = actor_arc.read().await;
            actors_data.push(actor.get_current_state());
        }
    }

    Json(serde_json::json!(actors_data))
}

async fn health_check_api() -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "status": "healthy",
        "service": "vm-cli",
        "version": env!("CARGO_PKG_VERSION"),
        "actors_count": REGISTRY.list_actor_ids().await.len()
    }))
}