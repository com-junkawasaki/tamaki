<!-- Auto-generated from osdk/ontology.mts + osdk/ontology.oac.kotoba. Do not hand-edit. -->
# com-junkawasaki/tamaki — Palantir OSDK & Kotoba OaC

- **Ontology RID**: `ri.ontology.main.ontology.com-junkawasaki-tamaki-v1`
- **Display Name**: Tamaki Digital Computing System
- **Verification State**: `hypothesis`
- **Canonical Interface**: `gov.DomainGovernedArtifact` (zero local interface duplication)
- **Canonical Parent Target**: `oac.SekaiShushuDomain`
- **Cross-Ontology Links (2)**: `tamakiVmOntologyToRepositoryAnchor` -> `gov.RepositoryAnchor`, `tamakiVmOntologyToCanonicalParent` -> `oac.SekaiShushuDomain`
- **Indexed Markdown Artifacts**: 7 (`osdk/docs-manifest.oac.kotoba`)

## Local ObjectTypes (6)
- `TamakiCrate` (PK: `entityId`) — A Rust crate within the Tamaki workspace, representing a modular component of the digital computing system.
- `DagTask` (PK: `entityId`) — A node in the directed acyclic graph representing a computational task scheduled by the Tamaki scheduler.
- `MemoryRegion` (PK: `entityId`) — A logical memory region managed by the Tamaki memory subsystem with access-pattern-aware allocation.
- `ComputeTile` (PK: `entityId`) — A heterogeneous computing tile in the Tamaki architecture representing a processing unit with specific capabilities.
- `AcademicPaper` (PK: `entityId`) — An academic publication artifact associated with the Tamaki system, including arxiv submissions and references.
- `BenchmarkSuite` (PK: `entityId`) — A collection of performance benchmarks measuring Tamaki system components against baseline metrics.
