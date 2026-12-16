export const REPO_FULL_NAME = "com-junkawasaki/tamaki" as const;
export const ONTOLOGY_RID = "ri.ontology.main.ontology.com-junkawasaki-tamaki-v1" as const;
export const ONTOLOGY_NAMESPACE = "com.junkawasaki.tamakivmontology" as const;
export const ONTOLOGY_API_NAME = "comJunkawasakiTamaki" as const;
export const ONTOLOGY_DISPLAY_NAME = "Tamaki Digital Computing System" as const;
export const ONTOLOGY_SUMMARY = "Ontology for the Tamaki autopoietic digital computing system VM, modeling its multi-crate architecture, DAG execution, memory hierarchy, and hardware abstraction layers." as const;
export const INTERFACE_API_NAME = "gov.DomainGovernedArtifact" as const;
export const CROSS_ONTOLOGY_MODE = true as const;
export const ONTOLOGY_VERIFICATION_STATE = "hypothesis" as const;
export const CANONICAL_PARENT_OBJECT = "oac.SekaiShushuDomain" as const;
export const CANONICAL_PARENT_INTERFACE = "gov.DomainGovernedArtifact" as const;
export const IMPORTED_ONTOLOGY_REFS = ["west-manifest.governance-core (gov.DomainGovernedArtifact, gov.RepositoryAnchor)","itonami.oac.keisan.shushu (oac.SekaiShushuDomain)"] as const;
export const CROSS_ONTOLOGY_LINKS = [
  {
    "apiName": "tamakiVmOntologyToRepositoryAnchor",
    "fromObject": "TamakiCrate",
    "targetObject": "gov.RepositoryAnchor",
    "targetOntology": "west-manifest.governance-core",
    "foreignKey": "repositoryAnchorId"
  },
  {
    "apiName": "tamakiVmOntologyToCanonicalParent",
    "fromObject": "TamakiCrate",
    "targetObject": "oac.SekaiShushuDomain",
    "targetOntology": "itonami.oac.keisan.shushu",
    "foreignKey": "canonicalTargetId"
  }
] as const;
export const MD_DOCS_INDEXED = 7 as const;
export const SDK_PACKAGE_NAME = "@itonami/tamaki-vm-ontology-osdk/1" as const;
export const GREEN_CROSS_ADR = "ADR-2608130100" as const;
export const CREDENTIAL_CARDS_ADR = "ADR-0093" as const;
export const RESERVED_YATAVERSE_PORT = 8788 as const;

export const EXECUTION_MODES = ["VALIDATE_ONLY", "VALIDATE_AND_EXECUTE"] as const;
export type ExecutionMode = (typeof EXECUTION_MODES)[number];

export const GOVERNANCE_STATUSES = ["admitted", "passed", "recorded", "blocked"] as const;
export type GovernanceStatus = (typeof GOVERNANCE_STATUSES)[number];

export const OBJECT_TYPE_PRIMARY_KEYS = {
  "TamakiCrate": "entityId",
  "DagTask": "entityId",
  "MemoryRegion": "entityId",
  "ComputeTile": "entityId",
  "AcademicPaper": "entityId",
  "BenchmarkSuite": "entityId"
} as const;
export const ACTION_BINDINGS = {
  "register-new-crate": {
    "objectType": "TamakiCrate",
    "primaryKey": "entityId"
  },
  "update-dag-task-status": {
    "objectType": "DagTask",
    "primaryKey": "entityId"
  },
  "provision-memory-region": {
    "objectType": "MemoryRegion",
    "primaryKey": "entityId"
  },
  "activate-compute-tile": {
    "objectType": "ComputeTile",
    "primaryKey": "entityId"
  },
  "submit-academic-paper": {
    "objectType": "AcademicPaper",
    "primaryKey": "entityId"
  },
  "run-benchmark-suite": {
    "objectType": "BenchmarkSuite",
    "primaryKey": "entityId"
  }
} as const;
export type ActionApiName = keyof typeof ACTION_BINDINGS;
