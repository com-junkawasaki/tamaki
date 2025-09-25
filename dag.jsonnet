local dag = {
  node(name, description, children=[]) :: {
    name: name,
    description: description,
    children: [dag.node(n.name, n.description, n.children) for n in children],
  },
  edge(from, to, label) :: {
    from: from,
    to: to,
    label: label,
  },
};

{
  name: 'DigitalComputingSystemVM',
  description: 'A VM to simulate the architecture described in the paper, based on a process network graph model.',

  // --- Nodes (Processes/Components) ---
  // The architecture is defined recursively.
  nodes: [
    dag.node('VM', 'The virtual machine instance.', [
      dag.node('ExecutionEngine', 'Core component for executing tasks.', [
        dag.node('VonNeumannCore', 'Executes sequential instructions, forming the baseline execution model.'),
        dag.node('DataflowRuntime', 'Manages DAG-based task execution for parallelism.', [
          dag.node('TaskScheduler', 'Schedules tasks on heterogeneous tiles considering critical paths, NUMA, and proximity.'),
          dag.node('MemoizationEngine', 'Caches computation results using a content-addressable scheme to eliminate redundancy.'),
        ]),
      ]),
      dag.node('VirtualHardware', 'Simulated heterogeneous hardware components (computing tiles).', [
        dag.node('CPU_Tile', 'General-purpose computation tile.'),
        dag.node('GPU_Tile', 'Tile for highly parallel computations.'),
        dag.node('CGRA_FPGA_Tile', 'Tile for reconfigurable computing.'),
        dag.node('PIM_Tile', 'Processing-in-Memory tile for data-intensive tasks.'),
      ]),
      dag.node('VirtualNetwork', 'Simulates the ring-tree topology with small-world shortcuts for inter-tile communication.'),
      dag.node('MemorySystem', 'Manages memory and storage for the VM.', [
        dag.node('ContentAddressableCache', 'Supports the MemoizationEngine.'),
        dag.node('MainMemory', 'The main addressable memory space for the VM.'),
      ]),
      dag.node('IO_Interface', 'Interface for communication between the VM and the Host system.'),
    ]),
  ],

  // --- Edges (Data/Control Flow) ---
  // Defines the topological sort for execution.
  edges: [
    // Task dispatch flow
    dag.edge('VM.ExecutionEngine.DataflowRuntime.TaskScheduler', 'VM.VirtualHardware.CPU_Tile', 'dispatch_task'),
    dag.edge('VM.ExecutionEngine.DataflowRuntime.TaskScheduler', 'VM.VirtualHardware.GPU_Tile', 'dispatch_task'),
    dag.edge('VM.ExecutionEngine.DataflowRuntime.TaskScheduler', 'VM.VirtualHardware.CGRA_FPGA_Tile', 'dispatch_task'),
    dag.edge('VM.ExecutionEngine.DataflowRuntime.TaskScheduler', 'VM.VirtualHardware.PIM_Tile', 'dispatch_task'),

    // Memoization/Caching flow
    dag.edge('VM.ExecutionEngine.DataflowRuntime.MemoizationEngine', 'VM.MemorySystem.ContentAddressableCache', 'lookup/store'),
    dag.edge('VM.ExecutionEngine.DataflowRuntime', 'VM.ExecutionEngine.DataflowRuntime.MemoizationEngine', 'check_cache_before_scheduling'),

    // Memory access flow
    dag.edge('VM.VirtualHardware.CPU_Tile', 'VM.MemorySystem.MainMemory', 'memory_access'),
    dag.edge('VM.VirtualHardware.GPU_Tile', 'VM.MemorySystem.MainMemory', 'memory_access'),
    // ... other tiles

    // Network communication flow
    dag.edge('VM.VirtualHardware.CPU_Tile', 'VM.VirtualNetwork', 'network_request'),
    dag.edge('VM.VirtualHardware.GPU_Tile', 'VM.VirtualNetwork', 'network_request'),
    // ... other tiles

    // IO flow
    dag.edge('VM.IO_Interface', 'HostSystem', 'io_request/response'),
  ],

  // --- Development Process ---
  development_process: {
    name: 'Development and Release Process',
    description: 'A DAG representing the steps for developing and releasing the VM.',
    nodes: [
      dag.node('Development', 'Code implementation and changes.', [
        dag.node('CommitChanges', 'Commit changes to version control.'),
      ]),
      dag.node('PreRelease', 'Steps to ensure code quality before a release.', [
        dag.node('RunChecks', 'Run static analysis and linting.'),
        dag.node('RunTests', 'Execute unit and integration tests.'),
      ]),
      dag.node('Release', 'The release process itself.', [
        dag.node('BumpVersion', 'Increment the project version number.'),
        dag.node('BuildRelease', 'Compile release artifacts.'),
        dag.node('TagRelease', 'Create a git tag for the new version.'),
        dag.node('Publish', 'Publish the release (e.g., to crates.io).'),
      ]),
    ],
    edges: [
      dag.edge('Development.CommitChanges', 'PreRelease.RunChecks', 'code_ready'),
      dag.edge('PreRelease.RunChecks', 'PreRelease.RunTests', 'checks_pass'),
      dag.edge('PreRelease.RunTests', 'Release.BumpVersion', 'tests_pass'),
      dag.edge('Release.BumpVersion', 'Release.BuildRelease', 'version_updated'),
      dag.edge('Release.BuildRelease', 'Release.TagRelease', 'build_succeeds'),
      dag.edge('Release.TagRelease', 'Release.Publish', 'tag_created'),
    ],
  },
}
