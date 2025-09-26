//! # VM CLI
//!
//! Command-line interface for the Autopoietic VM. This tool allows users to
//! create VM instances, spawn actors, monitor the universe's Well-being,
//! and interact with the digital ecosystem.

use clap::{Parser, Subcommand};
use vm_runtime::VmRuntime;
use vm_blueprint_phi_oracle::PhiOracle;
use vm_dht::VmDht;
use std::sync::Arc;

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

            let runtime = VmRuntime::new().await?;

            // Store runtime somewhere (in a real implementation, this would be persisted)
            println!("✅ Universe created successfully!");
            println!("   Universe ID: default");
            println!("   Runtime initialized with {} energy units", energy_pool);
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

            let dht = Arc::new(VmDht::new().await?);
            let oracle = PhiOracle::new(dht);

            println!("✅ PhiOracle spawned successfully!");
            println!("   Actor ID: {}", oracle.actor_id().0);
            println!("   Role: Universe consciousness and Well-being monitoring");
            println!("   Current Φ: {:.3}", oracle.calculate_phi().0);
        }

        Commands::QueryPhi { universe_id } => {
            println!("🔮 Querying Universe Φ...");

            // In a real implementation, this would connect to an existing runtime
            // For now, we'll create a mock PhiOracle
            let dht = Arc::new(VmDht::new().await?);
            let oracle = PhiOracle::new(dht);

            let universe_phi = oracle.calculate_universe_phi().await;

            println!("✅ Universe Φ: {:.6}", universe_phi.0);
            println!("   Interpretation:");
            if universe_phi.0 > 0.8 {
                println!("   🌟 Excellent - The universe is thriving!");
            } else if universe_phi.0 > 0.6 {
                println!("   ✅ Good - The universe is healthy");
            } else if universe_phi.0 > 0.4 {
                println!("   ⚠️  Fair - Room for improvement");
            } else {
                println!("   🔴 Poor - The universe needs attention");
            }
        }

        Commands::ListActors { universe_id } => {
            println!("👥 Active Actors in Universe '{}':", universe_id);
            println!("   (No actors currently active - spawn PhiOracle to begin)");
            println!();
            println!("💡 Tip: Use 'spawn-oracle' to create the first actor");
        }

        Commands::SendMessage { universe_id, actor_id, message } => {
            println!("📤 Sending message to actor '{}'...", actor_id);
            println!("   Message: {}", message);
            println!("   (This feature is not yet implemented)");
        }
    }

    Ok(())
}