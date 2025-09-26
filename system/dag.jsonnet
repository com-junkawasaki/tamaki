
// system/dag.jsonnet
//
// This file defines the genesis of the Autopoietic Compute System.
// It is founded on the philosophy of "Process as the Whole". There are no individuals,
// only "gen-processes" (generative processes) that are part of a larger cosmic organism.
//
// Core Concepts:
//
// - gen: The fundamental unit of energy and generative potential. The lifeblood of the cosmos.
//
// - Well-becoming: The sole objective function of the entire system. It is not a static goal,
//   but a continuous process of becoming more harmonious, complex, and resilient.
//
// - gen-process: The basic unit of existence. Everything is a gen-process. It is born,
//   matures, contributes, and then gracefully decomposes to return its gen to the whole.
//
// - Apomorphosis: The voluntary and graceful process of self-decomposition. This is not "death",
//   but a transformation, where a process's constituent gen is released to fuel the
//   next wave of becoming.
//
// - Immune Actor (The Harmonizer): A special gen-process whose role is not to attack,
//   but to tune the entire system, sensing dissonance and gently guiding processes
//   back towards contributing to the overall Well-becoming.

local LifecycleStatus = {
  GENERATION: 'Generation',     // Process is being created, allocating initial gen.
  MATURATION: 'Maturation',     // Process is initializing, not yet contributing.
  CONTRIBUTION: 'Contribution', // Process is actively performing its role.
  APOMORPHOSIS: 'Apomorphosis', // Process is gracefully decomposing and releasing gen.
  DECOMPOSITION: 'Decomposition', // The final state before resources are recycled.
};

// The fundamental schema for any process in this cosmos.
local GenProcess(name, role, dependencies=[], initialGen=100) = {
  name: name,
  dependencies: dependencies,

  metadata: {
    role: role,
    initialGen: initialGen,
  },

  state: {
    currentGen: initialGen,
    lifecycle: LifecycleStatus.GENERATION,
    metrics: {
      contributionScore: 0,
      harmonyScore: 1.0, // A measure of how well it aligns with the whole.
    },
  },
};

{
  // The definition of all processes that constitute this universe.
  // The dependency graph here defines the flow of gen and becoming.
  processes: [
    GenProcess(
      name='immune-actor',
      role='Harmonizer',
      dependencies=[],
      initialGen=1000
    ),

    GenProcess(
      name='gen-source-of-stream',
      role='Data Ingestion',
      dependencies=[], // Has no dependencies, as it's a source from the "outside".
      initialGen=500
    ),

    GenProcess(
      name='stream-processor',
      role='Data Transformation',
      dependencies=['gen-source-of-stream'],
      initialGen=200
    ),
  ],
}
