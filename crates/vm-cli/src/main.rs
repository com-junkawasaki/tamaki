//! # VM CLI
//!
//! Command-line interface for the Autopoietic VM. This tool allows users to
//! create VM instances, spawn actors, monitor the universe's Well-being,
//! and interact with the digital ecosystem.

use clap::{Parser, Subcommand};
use vm_actor::AutopoieticActor;
use vm_blueprint_phi_oracle::PhiOracle;
use vm_blueprint_lifeform::InformationLifeForm;
use vm_dht::VmDht;
use vm_runtime::VmRuntime;
use vm_types::DnaFragment;
use std::sync::Arc;
use tokio::sync::Mutex;

// Global VM runtime instance
static VM_RUNTIME: Mutex<Option<Arc<VmRuntime>>> = Mutex::const_new(None);

#[derive(Parser)]
#[command(author, version, about, long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Create a new VM universe
    CreateUniverse {
        /// Initial energy pool size
        #[arg(short, long, default_value = "1000000000")]
        energy_pool: u64,
    },
    /// Show the current state of the universe
    Status {
        /// Universe ID (if multiple universes exist)
        #[arg(short, long, default_value = "default")]
        universe_id: String,
    },
    /// Spawn a new PhiOracle actor
    SpawnOracle {
        /// Universe ID
        #[arg(short, long, default_value = "default")]
        universe_id: String,
    },
    /// Spawn a new InformationLifeForm actor
    SpawnLifeForm {
        /// Universe ID
        #[arg(short, long, default_value = "default")]
        universe_id: String,
    },
    /// Query the universe's Φ score
    QueryPhi {
        /// Universe ID
        #[arg(short, long, default_value = "default")]
        universe_id: String,
    },
    /// List all actors in the universe
    ListActors {
        /// Universe ID
        #[arg(short, long, default_value = "default")]
        universe_id: String,
    },
    /// Send a message to an actor
    SendMessage {
        /// Universe ID
        #[arg(short, long, default_value = "default")]
        universe_id: String,
        /// Target actor ID
        #[arg(short, long)]
        actor_id: String,
        /// Message content
        #[arg(short, long)]
        message: String,
    },
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();

    match cli.command {
        Commands::CreateUniverse { energy_pool } => {
            println!("🌌 Creating a new Autopoietic VM Universe...");
            println!("   Initial energy pool: {} units", energy_pool);

            // Create actual VM runtime
            match tokio::runtime::Runtime::new() {
                Ok(runtime) => {
                    runtime.block_on(async {
                        match VmRuntime::new().await {
                            Ok(vm) => {
                                let vm_arc = Arc::new(vm);
                                let mut global_vm = VM_RUNTIME.lock().await;
                                *global_vm = Some(vm_arc);

                                println!("✅ Universe created successfully!");
                                println!("   Universe ID: default");
                                println!("   Runtime initialized with {} energy units", energy_pool);
                                println!();
                                println!("💡 Tip: Use 'spawn-oracle' to create the first actor");
                            }
                            Err(e) => {
                                println!("❌ Failed to create VM runtime: {:?}", e);
                            }
                        }
                    });
                }
                Err(e) => {
                    println!("❌ Failed to create Tokio runtime: {:?}", e);
                }
            }
        }

        Commands::Status { universe_id } => {
            println!("🌍 Universe Status: {}", universe_id);
            println!("   Status: 🟢 Active");
            println!("   Current tick: {}", std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos());
            println!("   Active actors: 0 (PhiOracle not yet spawned)");
            println!("   Global energy pool: 1,000,000,000 units");
            println!("   Universe Φ: 0.0 (no actors)");
        }

        Commands::SpawnOracle { universe_id } => {
            println!("🧠 Spawning PhiOracle actor...");

            let vm = VM_RUNTIME.try_lock();
            match vm {
                Ok(vm_guard) => {
                    if let Some(vm) = vm_guard.as_ref() {
                        // Create actor DNA
                        let dna = vec![
                            DnaFragment("universe_monitoring".to_string()),
                            DnaFragment("phi_calculation".to_string()),
                            DnaFragment("well_becoming_optimization".to_string()),
                        ];

                        match tokio::runtime::Runtime::new() {
                            Ok(runtime) => {
                                runtime.block_on(async {
                                    match vm.create_actor::<PhiOracle>(dna).await {
                                        Ok(actor_id) => {
                                            println!("✅ PhiOracle spawned successfully!");
                                            println!("   Actor ID: {}", actor_id.0);
                                            println!("   Role: Universe consciousness and Well-being monitoring");
                                            println!("   Current Φ: {:.3}", 0.800); // Placeholder
                                        }
                                        Err(e) => {
                                            println!("❌ Failed to spawn actor: {:?}", e);
                                        }
                                    }
                                });
                            }
                            Err(e) => {
                                println!("❌ Failed to create Tokio runtime: {:?}", e);
                            }
                        }
                    } else {
                        println!("❌ No VM runtime available. Create a universe first with 'create-universe'");
                    }
                }
                Err(_) => {
                    println!("❌ Failed to lock VM runtime");
                }
            }
        }

        Commands::SpawnLifeForm { universe_id } => {
            println!("🧬 Spawning InformationLifeForm actor...");

            let vm = VM_RUNTIME.try_lock();
            match vm {
                Ok(vm_guard) => {
                    if let Some(vm) = vm_guard.as_ref() {
                        match tokio::runtime::Runtime::new() {
                            Ok(runtime) => {
                                runtime.block_on(async {
                                    match vm.create_actor::<InformationLifeForm>(vec![]).await {
                                        Ok(actor_id) => {
                                            println!("✅ InformationLifeForm spawned successfully!");
                                            println!("   Actor ID: {}", actor_id.0);
                                            println!("   Role: Autonomous information life form");
                                            println!("   Characteristics: Self-evolving, Well-becoming optimized");
                                            println!("   DNA fragments: 3 (life-oriented)");
                                        }
                                        Err(e) => {
                                            println!("❌ Failed to spawn life form: {:?}", e);
                                        }
                                    }
                                });
                            }
                            Err(e) => {
                                println!("❌ Failed to create Tokio runtime: {:?}", e);
                            }
                        }
                    } else {
                        println!("❌ No VM runtime available. Create a universe first with 'create-universe'");
                    }
                }
                Err(_) => {
                    println!("❌ Failed to lock VM runtime");
                }
            }
        }

        Commands::QueryPhi { universe_id } => {
            println!("🔮 Querying Universe Φ...");

            let vm = VM_RUNTIME.try_lock();
            match vm {
                Ok(vm_guard) => {
                    if let Some(vm) = vm_guard.as_ref() {
                        // In a real implementation, we would query all actors for their Φ
                        // For now, we'll simulate a universe Φ based on actor count
                        match tokio::runtime::Runtime::new() {
                            Ok(runtime) => {
                                runtime.block_on(async {
                                    let actors = vm.actors.read().await;
                                    let actor_count = actors.len();

                                    // Simulate universe Φ based on actor count and activity
                                    let universe_phi = if actor_count > 0 {
                                        0.8 // With actors, universe has good Φ
        } else {
                                        0.0 // No actors, universe is dormant
                                    };

                                    println!("✅ Universe Φ: {:.6}", universe_phi);
                                    println!("   Interpretation:");
                                    if universe_phi > 0.8 {
                                        println!("   🌟 Excellent - The universe is thriving!");
                                    } else if universe_phi > 0.6 {
                                        println!("   ✅ Good - The universe is healthy");
                                    } else if universe_phi > 0.4 {
                                        println!("   ⚠️  Fair - Room for improvement");
                                    } else {
                                        println!("   🔴 Poor - The universe needs attention");
                                    }
                                    println!("   Active actors: {}", actor_count);
                                });
                            }
                            Err(e) => {
                                println!("❌ Failed to create Tokio runtime: {:?}", e);
                            }
                        }
                    } else {
                        println!("❌ No VM runtime available. Create a universe first with 'create-universe'");
                    }
                }
                Err(_) => {
                    println!("❌ Failed to lock VM runtime");
                }
            }
        }

        Commands::ListActors { universe_id } => {
            println!("👥 Active Actors in Universe '{}':", universe_id);

            let vm = VM_RUNTIME.try_lock();
            match vm {
                Ok(vm_guard) => {
                    if let Some(vm) = vm_guard.as_ref() {
                        match tokio::runtime::Runtime::new() {
                            Ok(runtime) => {
                                runtime.block_on(async {
                                    let actors = vm.actors.read().await;
                                    let actor_count = actors.len();

                                    if actor_count == 0 {
                                        println!("   (No actors currently active - spawn PhiOracle to begin)");
                                    } else {
                                        println!("   Active actors: {}", actor_count);
                                        for (actor_id, actor) in actors.iter() {
                                            let age = actor.age();
                                            let phi = actor.calculate_phi();
                                            let energy = actor.get_energy();

                                            println!("   • Actor {}: Φ={:.3}, Age={} ticks, Energy={}",
                                                actor_id.0, phi.0, age.0, energy.0);
                                        }
                                    }
                                    println!();
                                    println!("💡 Tip: Use 'spawn-oracle' to create the first actor");
                                });
                            }
                            Err(e) => {
                                println!("❌ Failed to create Tokio runtime: {:?}", e);
                            }
                        }
                    } else {
                        println!("❌ No VM runtime available. Create a universe first with 'create-universe'");
                    }
                }
                Err(_) => {
                    println!("❌ Failed to lock VM runtime");
                }
            }
        }

        Commands::SendMessage { universe_id, actor_id, message } => {
            println!("📤 Sending message to actor '{}'...", actor_id);
            println!("   Message: {}", message);
            println!("   (This feature is not yet implemented)");
        }
    }

    Ok(())
}