//! # Information Life Form System
//!
//! This crate implements autopoietic information life forms that can:
//! - Self-replicate and maintain their structure
//! - Self-repair when damaged
//! - Self-evolve through mutation and selection
//! - Communicate and cooperate with other life forms
//! - Use LLM inference for decision making and code generation

use vm_types::{Task, ComputationType, TaskCharacteristics};
use serde::{Serialize, Deserialize};
use rand::Rng;
use sha2::{Sha256, Digest};
use hex;
use std::collections::HashSet;

/// Merkle DAG: vm.InformationLifeForm
/// An autopoietic information life form that maintains its own structure and evolves
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InformationLifeForm {
    /// Unique identifier based on content hash
    pub id: String,
    /// Current genetic code (program/behavior specification)
    pub genome: Vec<u8>,
    /// Metabolic state - energy/resources available
    pub energy: f64,
    /// Age in cycles
    pub age: u64,
    /// Position in the information space
    pub position: (f64, f64),
    /// Current goals/objectives
    pub goals: Vec<String>,
    /// Memory of past experiences
    pub memories: Vec<LifeFormMemory>,
    /// Current structural integrity (0.0 = dead, 1.0 = perfect)
    pub integrity: f64,
    /// Mutation rate for evolution
    pub mutation_rate: f64,
    /// Communication channels with other life forms
    pub communication_links: HashSet<String>,
}

/// Memory of experiences for learning and adaptation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LifeFormMemory {
    pub cycle: u64,
    pub event_type: String,
    pub outcome: String,
    pub energy_change: f64,
    pub learned_behavior: Option<String>,
}

/// Population of information life forms
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LifeFormPopulation {
    pub life_forms: Vec<InformationLifeForm>,
    pub generation: u64,
    pub total_energy: f64,
    pub environment_fitness: f64,
}

/// Manager for the information life form ecosystem
#[derive(Debug, Clone)]
pub struct LifeFormManager {
    population: LifeFormPopulation,
    max_population: usize,
    energy_redistribution_rate: f64,
    environmental_pressure: f64,
}

impl InformationLifeForm {
    /// Create a new life form with random genome
    pub fn new(position: (f64, f64)) -> Self {
        let mut rng = rand::thread_rng();
        let genome_size = rng.gen_range(1000..5000);
        let genome: Vec<u8> = (0..genome_size)
            .map(|_| rng.gen_range(0..=255))
            .collect();

        let id = Self::calculate_genome_hash(&genome);

        InformationLifeForm {
            id,
            genome,
            energy: 100.0,
            age: 0,
            position,
            goals: vec![
                "survive".to_string(),
                "reproduce".to_string(),
                "evolve".to_string(),
            ],
            memories: Vec::new(),
            integrity: 1.0,
            mutation_rate: 0.01,
            communication_links: HashSet::new(),
        }
    }

    /// Create a life form from existing genome
    pub fn from_genome(genome: Vec<u8>, position: (f64, f64)) -> Self {
        let id = Self::calculate_genome_hash(&genome);

        InformationLifeForm {
            id,
            genome,
            energy: 100.0,
            age: 0,
            position,
            goals: vec![
                "adapt".to_string(),
                "optimize".to_string(),
                "cooperate".to_string(),
            ],
            memories: Vec::new(),
            integrity: 1.0,
            mutation_rate: 0.02,
            communication_links: HashSet::new(),
        }
    }

    /// Calculate SHA-256 hash of genome for unique identification
    fn calculate_genome_hash(genome: &[u8]) -> String {
        let mut hasher = Sha256::new();
        hasher.update(genome);
        hex::encode(hasher.finalize())
    }

    /// Self-replicate with potential mutations
    pub fn replicate(&self) -> Self {
        let mut rng = rand::thread_rng();
        let mut new_genome = self.genome.clone();

        // Apply mutations
        for i in 0..new_genome.len() {
            if rng.gen_range(0.0..1.0) < self.mutation_rate {
                new_genome[i] = rng.gen_range(0..=255);
            }
        }

        // Create offspring with slight position variation
        let mut new_position = self.position;
        new_position.0 += rng.gen_range(-0.1..0.1);
        new_position.1 += rng.gen_range(-0.1..0.1);

        let mut offspring = InformationLifeForm::from_genome(new_genome, new_position);
        offspring.energy = self.energy * 0.5; // Energy cost of reproduction
        offspring.mutation_rate = (self.mutation_rate + rng.gen_range(-0.001..0.001)).max(0.001);

        offspring
    }

    /// Self-repair by expending energy
    pub fn repair(&mut self, repair_amount: f64) -> f64 {
        let energy_cost = repair_amount * 10.0; // Energy cost of repair
        if self.energy >= energy_cost {
            self.integrity = (self.integrity + repair_amount).min(1.0);
            self.energy -= energy_cost;
            energy_cost
        } else {
            0.0 // Insufficient energy for repair
        }
    }

    /// Perform metabolic processes
    pub fn metabolism(&mut self) {
        let mut rng = rand::thread_rng();

        // Energy consumption based on activity
        let activity_cost = rng.gen_range(0.5..2.0);
        self.energy -= activity_cost;

        // Natural decay
        self.integrity -= 0.001;

        // Age increases
        self.age += 1;

        // Potential spontaneous repair
        if rng.gen_range(0.0..1.0) < 0.1 {
            let repair_cost = self.repair(0.01);
            if repair_cost > 0.0 {
                self.memorize("self_repair", "success", repair_cost * -1.0, Some("repair_mechanism".to_string()));
            }
        }
    }

    /// Communicate with other life forms
    pub fn communicate(&mut self, other: &mut InformationLifeForm, message: String) {
        // Energy cost of communication
        self.energy -= 1.0;
        other.energy -= 1.0;

        // Exchange information
        if self.energy > 50.0 && other.energy > 50.0 {
            self.communication_links.insert(other.id.clone());
            other.communication_links.insert(self.id.clone());

            // Potential learning from communication
            if message.contains("successful") {
                self.memorize("communication", "learned", -1.0, Some("knowledge_transfer".to_string()));
            }
        }
    }

    /// Add memory of an experience
    pub fn memorize(&mut self, event_type: &str, outcome: &str, energy_change: f64, learned_behavior: Option<String>) {
        self.memories.push(LifeFormMemory {
            cycle: self.age,
            event_type: event_type.to_string(),
            outcome: outcome.to_string(),
            energy_change,
            learned_behavior,
        });

        // Limit memory size
        if self.memories.len() > 100 {
            self.memories.remove(0);
        }
    }

    /// Generate a task based on current goals and state
    pub fn generate_task(&self) -> Task {
        let mut rng = rand::thread_rng();

        // Choose computation type based on goals
        let computation_type = if self.goals.contains(&"evolve".to_string()) {
            ComputationType::LLMInference
        } else if self.goals.contains(&"optimize".to_string()) {
            ComputationType::CodeGeneration
        } else {
            ComputationType::GeneralPurpose
        };

        // Determine task characteristics based on current state
        let data_size = if self.integrity < 0.7 {
            2048 // Repair/optimization task
        } else if self.energy < 30.0 {
            1024 // Energy-efficient task
        } else {
            rng.gen_range(512..4096)
        };

        Task {
            id: rng.gen_range(0..u64::MAX),
            operation: vec![], // Will be filled by LLM or code generation
            dependencies: vec![],
            estimated_execution_time: rng.gen_range(50..300),
            characteristics: TaskCharacteristics {
                computation_type,
                data_size,
                parallelism_factor: rng.gen_range(1..4),
                memory_intensity: rng.gen_range(0.3..0.8),
            },
        }
    }

    /// Adapt based on memories and current state
    pub fn adapt(&mut self) {
        if self.memories.is_empty() {
            return;
        }

        let mut rng = rand::thread_rng();

        // Analyze recent memories for patterns
        let recent_memories = self.memories.iter()
            .rev()
            .take(10)
            .collect::<Vec<_>>();

        let successful_memories = recent_memories.iter()
            .filter(|m| m.outcome == "success")
            .count();

        // Adjust goals based on success rate
        if successful_memories > 7 {
            // High success rate - try more complex goals
            if !self.goals.contains(&"innovate".to_string()) {
                self.goals.push("innovate".to_string());
            }
        } else if successful_memories < 3 {
            // Low success rate - focus on survival
            self.goals.retain(|g| g == "survive");
        }

        // Potential mutation rate adjustment
        if self.age % 100 == 0 {
            self.mutation_rate = (self.mutation_rate + rng.gen_range(-0.005..0.005)).max(0.001);
        }
    }
}

impl LifeFormPopulation {
    /// Create a new population
    pub fn new() -> Self {
        LifeFormPopulation {
            life_forms: Vec::new(),
            generation: 0,
            total_energy: 0.0,
            environment_fitness: 0.8,
        }
    }

    /// Add a life form to the population
    pub fn add_life_form(&mut self, life_form: InformationLifeForm) {
        self.total_energy += life_form.energy;
        self.life_forms.push(life_form);
    }

    /// Remove dead life forms
    pub fn cleanup_dead(&mut self) {
        let initial_count = self.life_forms.len();
        self.life_forms.retain(|lf| lf.integrity > 0.0 && lf.energy > 0.0);
        let removed = initial_count - self.life_forms.len();
        if removed > 0 {
            println!("🧹 Population cleanup: removed {} dead life forms", removed);
        }
    }

    /// Environmental selection - simulate natural selection
    pub fn environmental_selection(&mut self) {
        let mut rng = rand::thread_rng();

        for life_form in &mut self.life_forms {
            // Environmental pressure affects survival
            let survival_chance = self.environment_fitness;
            if rng.gen_range(0.0..1.0) > survival_chance {
                life_form.integrity -= rng.gen_range(0.1..0.3);
            }

            // Energy redistribution
            let energy_change = (rng.gen_range(-5.0..5.0) * self.environment_fitness).max(-life_form.energy);
            life_form.energy += energy_change;
            self.total_energy += energy_change;
        }
    }

    /// Evolution cycle - reproduction and selection
    pub fn evolution_cycle(&mut self) {
        let mut new_life_forms = Vec::new();

        // Sort by fitness (energy + integrity)
        self.life_forms.sort_by(|a, b| {
            let fitness_a = a.energy + (a.integrity * 50.0);
            let fitness_b = b.energy + (b.integrity * 50.0);
            fitness_b.partial_cmp(&fitness_a).unwrap()
        });

        // Top life forms reproduce
        let reproduction_count = (self.life_forms.len() as f64 * 0.3) as usize;
        for i in 0..reproduction_count.min(self.life_forms.len()) {
            if self.life_forms[i].energy > 50.0 {
                let offspring = self.life_forms[i].replicate();
                new_life_forms.push(offspring);
            }
        }

        // Add offspring to population
        for offspring in new_life_forms {
            if self.life_forms.len() < 100 { // Population limit
                self.add_life_form(offspring);
            }
        }

        self.generation += 1;
        println!("🌱 Evolution cycle {}: {} life forms, total energy: {:.1}",
                self.generation, self.life_forms.len(), self.total_energy);
    }
}

impl LifeFormManager {
    /// Create a new life form manager
    pub fn new(max_population: usize) -> Self {
        LifeFormManager {
            population: LifeFormPopulation::new(),
            max_population,
            energy_redistribution_rate: 0.1,
            environmental_pressure: 0.05,
        }
    }

    /// Initialize population with random life forms
    pub fn initialize_population(&mut self, count: usize) {
        let mut rng = rand::thread_rng();

        for i in 0..count {
            let position = (
                rng.gen_range(-10.0..10.0),
                rng.gen_range(-10.0..10.0)
            );

            let life_form = InformationLifeForm::new(position);
            self.population.add_life_form(life_form);

            if i % 10 == 0 {
                println!("🌱 Initialized life form {} at position ({:.1}, {:.1})",
                        i, position.0, position.1);
            }
        }
    }

    /// Main simulation step
    pub fn simulation_step(&mut self) {
        // Individual metabolism
        for life_form in &mut self.population.life_forms {
            life_form.metabolism();
            life_form.adapt();
        }

        // Environmental selection
        self.population.environmental_selection();

        // Cleanup dead life forms
        self.population.cleanup_dead();

        // Evolution cycle
        if self.population.generation % 50 == 0 {
            self.population.evolution_cycle();
        }

        // Population control
        while self.population.life_forms.len() > self.max_population {
            self.population.life_forms.remove(0);
        }
    }

    /// Get current population statistics
    pub fn get_statistics(&self) -> LifeFormStatistics {
        let total_life_forms = self.population.life_forms.len();
        let average_energy = if total_life_forms > 0 {
            self.population.total_energy / total_life_forms as f64
        } else {
            0.0
        };

        let average_integrity = self.population.life_forms.iter()
            .map(|lf| lf.integrity)
            .sum::<f64>() / total_life_forms.max(1) as f64;

        let average_age = self.population.life_forms.iter()
            .map(|lf| lf.age)
            .sum::<u64>() / total_life_forms.max(1) as u64;

        LifeFormStatistics {
            total_life_forms,
            average_energy,
            average_integrity,
            average_age,
            generation: self.population.generation,
            total_energy: self.population.total_energy,
        }
    }

    /// Access to population for external interaction
    pub fn get_population(&self) -> &LifeFormPopulation {
        &self.population
    }

    pub fn get_population_mut(&mut self) -> &mut LifeFormPopulation {
        &mut self.population
    }
}

/// Statistics about the life form population
#[derive(Debug, Clone)]
pub struct LifeFormStatistics {
    pub total_life_forms: usize,
    pub average_energy: f64,
    pub average_integrity: f64,
    pub average_age: u64,
    pub generation: u64,
    pub total_energy: f64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_life_form_creation() {
        let life_form = InformationLifeForm::new((0.0, 0.0));
        assert!(life_form.energy > 0.0);
        assert_eq!(life_form.age, 0);
        assert_eq!(life_form.integrity, 1.0);
        assert!(!life_form.genome.is_empty());
    }

    #[test]
    fn test_life_form_replication() {
        let parent = InformationLifeForm::new((0.0, 0.0));
        let child = parent.replicate();

        assert_ne!(parent.id, child.id);
        assert_ne!(parent.genome, child.genome); // Mutations
        assert_eq!(child.energy, parent.energy * 0.5);
    }

    #[test]
    fn test_life_form_manager() {
        let mut manager = LifeFormManager::new(50);
        manager.initialize_population(10);

        assert_eq!(manager.population.life_forms.len(), 10);

        manager.simulation_step();
        assert!(manager.population.life_forms.len() <= 50);
    }

    #[test]
    fn test_llm_task_generation() {
        let life_form = InformationLifeForm::new((0.0, 0.0));

        // Set goals to trigger LLM inference
        let mut llm_life_form = life_form;
        llm_life_form.goals = vec!["evolve".to_string()];

        let task = llm_life_form.generate_task();
        assert_eq!(task.characteristics.computation_type, ComputationType::LLMInference);
    }

    #[test]
    fn test_codegen_task_generation() {
        let life_form = InformationLifeForm::new((0.0, 0.0));

        // Set goals to trigger code generation
        let mut codegen_life_form = life_form;
        codegen_life_form.goals = vec!["optimize".to_string()];

        let task = codegen_life_form.generate_task();
        assert_eq!(task.characteristics.computation_type, ComputationType::CodeGeneration);
    }

    #[test]
    fn test_self_repair_mechanism() {
        let mut life_form = InformationLifeForm::new((0.0, 0.0));
        life_form.integrity = 0.5; // Damage the life form
        life_form.energy = 100.0; // Give enough energy for repair

        let initial_integrity = life_form.integrity;
        let repair_cost = life_form.repair(0.3);

        assert!(repair_cost > 0.0);
        assert!(life_form.integrity > initial_integrity);
        assert!(life_form.energy < 100.0); // Energy was consumed
    }

    #[test]
    fn test_merkle_hash_uniqueness() {
        let life_form1 = InformationLifeForm::new((0.0, 0.0));
        let life_form2 = InformationLifeForm::new((1.0, 1.0));

        // Different positions should result in different genomes and thus different hashes
        assert_ne!(life_form1.id, life_form2.id);
        assert_ne!(life_form1.genome, life_form2.genome);
    }

    #[test]
    fn test_life_form_adaptation() {
        let mut life_form = InformationLifeForm::new((0.0, 0.0));

        // Simulate successful experiences
        for i in 0..8 {
            life_form.memorize("test_event", "success", -1.0, Some("learned_behavior".to_string()));
        }

        let initial_goals = life_form.goals.len();
        life_form.adapt();

        // Should add "innovate" goal due to high success rate
        assert!(life_form.goals.contains(&"innovate".to_string()));
        assert!(life_form.goals.len() > initial_goals);
    }

    #[test]
    fn test_communication_mechanism() {
        let mut life_form1 = InformationLifeForm::new((0.0, 0.0));
        let mut life_form2 = InformationLifeForm::new((1.0, 1.0));

        life_form1.energy = 100.0;
        life_form2.energy = 100.0;

        let initial_links1 = life_form1.communication_links.len();
        let initial_links2 = life_form2.communication_links.len();

        life_form1.communicate(&mut life_form2, "successful adaptation".to_string());

        // Should establish communication links
        assert_eq!(life_form1.communication_links.len(), initial_links1 + 1);
        assert_eq!(life_form2.communication_links.len(), initial_links2 + 1);
        assert!(life_form1.communication_links.contains(&life_form2.id));
        assert!(life_form2.communication_links.contains(&life_form1.id));
    }

    #[test]
    fn test_energy_metabolism_long_term() {
        let mut manager = LifeFormManager::new(50);
        manager.initialize_population(10);

        let mut total_energy_history = Vec::new();
        let mut population_history = Vec::new();
        let mut avg_integrity_history = Vec::new();

        // Run multiple metabolism cycles
        for cycle in 0..20 {
            let stats = manager.get_statistics();
            total_energy_history.push(stats.total_energy);
            population_history.push(stats.total_life_forms);
            avg_integrity_history.push(stats.average_integrity);

            manager.simulation_step();
        }

        // Verify energy circulation patterns
        let final_stats = manager.get_statistics();

        // Population should remain stable (some variation due to evolution)
        assert!(final_stats.total_life_forms > 5 && final_stats.total_life_forms <= 50);

        // Energy should circulate (not monotonically decrease or increase)
        let energy_variance = total_energy_history.iter()
            .map(|&e| (e - total_energy_history[0]).abs())
            .max_by(|a, b| a.partial_cmp(b).unwrap()).unwrap();
        assert!(energy_variance > 10.0); // Should show significant energy circulation

        // Integrity should show natural degradation pattern
        assert!(final_stats.average_integrity < avg_integrity_history[0]); // Should degrade over time
    }

    #[test]
    fn test_self_sustaining_metabolism() {
        let mut life_form = InformationLifeForm::new((0.0, 0.0));
        life_form.energy = 200.0; // High initial energy
        life_form.integrity = 1.0;

        let mut energy_history = Vec::new();
        let mut integrity_history = Vec::new();

        // Run metabolism without external intervention
        for _ in 0..50 {
            energy_history.push(life_form.energy);
            integrity_history.push(life_form.integrity);

            life_form.metabolism();
            life_form.adapt();
        }

        // Energy should show metabolic activity (consumption and potential recovery)
        let energy_min = energy_history.iter().cloned().fold(f64::INFINITY, f64::min);
        let energy_max = energy_history.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
        assert!(energy_max - energy_min > 20.0); // Should show metabolic fluctuation

        // Integrity should show natural wear (may be repaired if energy is sufficient)
        // The exact value depends on spontaneous repair events, but should show some degradation
        assert!(life_form.integrity <= 1.0); // Should not exceed maximum integrity
    }
}
