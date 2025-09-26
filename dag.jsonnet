local dag = {
  // Helper functions for defining relationships, kept for conceptual clarity.
  edge(from, to, label) :: {
    from: from,
    to: to,
    label: label,
  },
};

{
  name: 'Autopoietic VM with Well-becoming Principle',
  description: 'An ecosystem of Autopoietic Actors driven by the Meta-DNA law of Well-becoming (Φ). ' +
               'The system is designed to intrinsically evolve towards greater efficiency, resilience, synergy, and evolvability.',

  // --- Meta-DNA: The immutable physical laws of this digital universe ---
  meta_dna: {
    // The core principle driving evolution.
    well_becoming_principle: {
      description: 'The fundamental drive for the system and its components to evolve towards a state of higher "Well-becoming" (Φ).',
      phi_metrics: [
        'Efficiency(energy_per_task)',
        'Resilience(recovery_time_from_faults)',
        'Synergy(positive_emergent_outcomes_from_interaction)',
        'Evolvability(rate_of_successful_dna_adaptation)',
        'Integrity(consistency_with_source_chain_and_meta_dna)',
      ],
    },

    // The laws that enforce the Well-becoming principle.
    laws: [
      {
        name: 'GenerationalPrecedence',
        description: 'Child Actors are sovereign. The Well-becoming of future generations is prioritized in resource allocation. Harming a child actor incurs a severe Φ penalty.',
      },
      {
        name: 'FiniteLifespan',
        description: 'Actors have a base lifespan of 1205 days (approx 3.3 years), a fixed number of ticks. Exceptionally high Φ can grant a modest extension. Upon death, resources are recycled.',
      },
      {
        name: 'EnergeticGradient',
        description: 'Actions that increase an actor\'s Φ score receive an energy bonus. Actions that decrease it incurs a penalty.',
      },
      {
        name: 'SelectiveInteraction',
        description: 'Actors are incentivized to interact with other actors that have a higher Φ score.',
      },
      {
        name: 'ConservationOfEnergy',
        description: 'Energy cannot be created or destroyed, only transformed. The total energy in the VM is constant.',
      },
      {
        name: 'VerifiableSourceChains',
        description: 'All state changes and interactions must be recorded on the actor\'s immutable source chain, verifiable by peers.',
      },
    ],
  },

  // --- Actor Blueprints: Templates for creating actors ---
  actor_blueprints: {
    InformationLifeForm: {
      description: 'The primary inhabitant of the VM. A self-evolving actor capable of modifying its own Actor-DNA.',
      initial_actor_dna: [
        'strategy:ExploreAndExploit',
        'goal:MaximizeOwnPhi',
        'replication_condition:Phi > 100 && Energy > 50',
      ],
    },
    TaskScheduler: {
      description: 'Schedules computational tasks on hardware tiles, optimizing for Φ of the whole system.',
      initial_actor_dna: [
        'strategy:HEFT_with_Phi_weighting',
      ],
    },
    VirtualHardwareTile: {
      description: 'Base blueprint for all hardware tiles (CPU, GPU, etc.). Executes tasks and reports metrics.',
      initial_actor_dna: [
        'operation:ExecuteTask',
        'report_metrics:EnergyUsage,ExecutionTime',
      ],
    },
    PhiOracle: {
      description: 'A special system actor that monitors the network, collects metrics, and calculates Φ scores for actors and the system.',
      initial_actor_dna: [
        'strategy:AggregateMetricsFromDHT',
        'function:CalculatePhi',
      ],
    },
    // ... Other actor blueprints like CodeGen_Tile, LLM_Tile etc. would be defined here.
  },

  // --- Genesis Configuration: The initial state of the universe ---
  genesis_configuration: {
    description: 'Defines the initial population of actors and their relationships at the birth of the VM.',
    initial_actors: [
      { name: 'genesis_scheduler', blueprint: 'TaskScheduler' },
      { name: 'genesis_cpu_tile_1', blueprint: 'VirtualHardwareTile' },
      { name: 'genesis_cpu_tile_2', blueprint: 'VirtualHardwareTile' },
      { name: 'genesis_phi_oracle', blueprint: 'PhiOracle' },
      { name: 'adam_life_form_1', blueprint: 'InformationLifeForm' },
    ],
    supervision_topology: [
      // Defines which actor supervises (e.g., restarts on failure) which other actors.
      // Example: A system supervisor might oversee the core actors.
      dag.edge('system_supervisor', 'genesis_scheduler', 'supervises'),
      dag.edge('system_supervisor', 'genesis_phi_oracle', 'supervises'),
    ],
  },
}
