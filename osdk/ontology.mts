import {
  type InterfaceType,
  type ObjectType,
  OntologyEntityTypeEnum,
  defineCreateObjectAction,
  defineLink,
  defineObject,
  importOntologyEntity,
  importSharedPropertyType,
} from "@osdk/maker";

const str = () => ({ type: "string" as const });
const int = () => ({ type: "integer" as const });
const dbl = () => ({ type: "double" as const });
const bool = () => ({ type: "boolean" as const });
const ts = () => ({ type: "timestamp" as const });

const oneOf = (values: readonly string[]) => ({
  type: "oneOf" as const,
  oneOf: values.map((value) => ({
    label: value,
    value: { type: "string" as const, string: value },
  })),
});

const reqStr = () => ({ customParameterType: "string" as const, required: true });
const reqInt = () => ({ customParameterType: "integer" as const, required: true });
const reqDbl = () => ({ customParameterType: "double" as const, required: true });
const reqBool = () => ({ customParameterType: "boolean" as const, required: true });
const reqTs = () => ({ customParameterType: "timestamp" as const, required: true });
const reqChoice = (values: readonly string[]) => ({
  customParameterType: "string" as const,
  required: true,
  allowedValues: oneOf(values),
});

// Canonical SharedPropertyTypes imported from com-junkawasaki/west-manifest governance-core (zero local duplication)
export const sptValidationDigest = importSharedPropertyType({
  apiName: "validationDigest",
  packageName: "gov",
  typeHint: "string",
});
export const sptExecutionMode = importSharedPropertyType({
  apiName: "executionMode",
  packageName: "gov",
  typeHint: "string",
});
export const sptEgressPermitted = importSharedPropertyType({
  apiName: "egressPermitted",
  packageName: "gov",
  typeHint: "boolean",
});
export const sptGovernanceStatus = importSharedPropertyType({
  apiName: "governanceStatus",
  packageName: "gov",
  typeHint: "string",
});

// Canonical InterfaceType imported from west-manifest.governance-core
export const extDomainGovernedArtifact = {
  __type: OntologyEntityTypeEnum.INTERFACE_TYPE,
  apiName: "gov.DomainGovernedArtifact",
  displayMetadata: {
    displayName: "DomainGovernedArtifact",
    description: "Canonical governed artifact interface imported from west-manifest governance-core.",
  },
  status: { type: "active" as const },
  extendsInterfaces: [],
  links: [],
  propertiesV2: {
    "gov.validationDigest": { required: true, sharedPropertyType: sptValidationDigest },
    "gov.executionMode": { required: true, sharedPropertyType: sptExecutionMode },
    "gov.egressPermitted": { required: true, sharedPropertyType: sptEgressPermitted },
    "gov.governanceStatus": { required: true, sharedPropertyType: sptGovernanceStatus },
  },
  propertiesV3: {
    "gov.validationDigest": { required: true, sharedPropertyType: sptValidationDigest },
    "gov.executionMode": { required: true, sharedPropertyType: sptExecutionMode },
    "gov.egressPermitted": { required: true, sharedPropertyType: sptEgressPermitted },
    "gov.governanceStatus": { required: true, sharedPropertyType: sptGovernanceStatus },
  },
} as const;
importOntologyEntity(extDomainGovernedArtifact as unknown as Parameters<typeof importOntologyEntity>[0]);

// Canonical parent ObjectTypes imported for cross-ontology defineLink
export const extRepositoryAnchor = {
  __type: OntologyEntityTypeEnum.OBJECT_TYPE,
  apiName: "gov.RepositoryAnchor",
  displayName: "Repository Anchor",
  pluralDisplayName: "Repository Anchors",
  primaryKeyPropertyApiName: "repoId",
  titlePropertyApiName: "repoId",
  properties: [
    { apiName: "repoId", type: "string", displayName: "Repository ID" },
    { apiName: "org", type: "string", displayName: "Owned Organization" },
    { apiName: "verificationState", type: "string", displayName: "Verification State" },
  ],
} as const;
importOntologyEntity(extRepositoryAnchor as unknown as Parameters<typeof importOntologyEntity>[0]);

export const extCanonicalParent = {
  __type: OntologyEntityTypeEnum.OBJECT_TYPE,
  apiName: "oac.SekaiShushuDomain",
  displayName: "Sekai Shushu Domain",
  pluralDisplayName: "Sekai Shushu Domains",
  primaryKeyPropertyApiName: "domainId",
  titlePropertyApiName: "domainId",
  properties: [
    { apiName: "domainId", type: "string", displayName: "Canonical Parent ID" },
    { apiName: "canonicalCode", type: "string", displayName: "Canonical Code" },
  ],
} as const;
importOntologyEntity(extCanonicalParent as unknown as Parameters<typeof importOntologyEntity>[0]);

const interfaceMapping = [
  {
    implements: extDomainGovernedArtifact as unknown as InterfaceType,
    propertyMapping: [
      { interfaceProperty: "gov.validationDigest", mapsTo: "validationDigest" },
      { interfaceProperty: "gov.executionMode", mapsTo: "executionMode" },
      { interfaceProperty: "gov.egressPermitted", mapsTo: "egressPermitted" },
      { interfaceProperty: "gov.governanceStatus", mapsTo: "governanceStatus" },
    ],
  },
];

export const objTamakiCrate = defineObject({
  apiName: "TamakiCrate",
  displayName: "Tamaki Crate",
  pluralDisplayName: "Tamaki Crates",
  description: "A Rust crate within the Tamaki workspace, representing a modular component of the digital computing system.",
  primaryKeyPropertyApiName: "entityId",
  titlePropertyApiName: "entityId",
  implementsInterfaces: interfaceMapping,
  properties: {
    entityId: str(),
    crateName: str(),
    edition: str(),
    hasBenchmarks: bool(),
    lastModified: ts(),
    repositoryAnchorId: str(),
    canonicalTargetId: str(),
    ontologyVerificationState: str(),
    validationDigest: { type: "string" as const, sharedPropertyType: sptValidationDigest },
    executionMode: { type: "string" as const, sharedPropertyType: sptExecutionMode },
    egressPermitted: { type: "boolean" as const, sharedPropertyType: sptEgressPermitted },
    governanceStatus: { type: "string" as const, sharedPropertyType: sptGovernanceStatus },
    createdAt: ts(),
    updatedAt: ts(),
  },
});

export const objDagTask = defineObject({
  apiName: "DagTask",
  displayName: "DAG Task",
  pluralDisplayName: "DAG Tasks",
  description: "A node in the directed acyclic graph representing a computational task scheduled by the Tamaki scheduler.",
  primaryKeyPropertyApiName: "entityId",
  titlePropertyApiName: "entityId",
  implementsInterfaces: interfaceMapping,
  properties: {
    entityId: str(),
    taskLabel: str(),
    executionTimeMicroseconds: dbl(),
    dependencyCount: int(),
    isMemoized: bool(),
    repositoryAnchorId: str(),
    canonicalTargetId: str(),
    ontologyVerificationState: str(),
    validationDigest: { type: "string" as const, sharedPropertyType: sptValidationDigest },
    executionMode: { type: "string" as const, sharedPropertyType: sptExecutionMode },
    egressPermitted: { type: "boolean" as const, sharedPropertyType: sptEgressPermitted },
    governanceStatus: { type: "string" as const, sharedPropertyType: sptGovernanceStatus },
    createdAt: ts(),
    updatedAt: ts(),
  },
});

export const objMemoryRegion = defineObject({
  apiName: "MemoryRegion",
  displayName: "Memory Region",
  pluralDisplayName: "Memory Regions",
  description: "A logical memory region managed by the Tamaki memory subsystem with access-pattern-aware allocation.",
  primaryKeyPropertyApiName: "entityId",
  titlePropertyApiName: "entityId",
  implementsInterfaces: interfaceMapping,
  properties: {
    entityId: str(),
    regionLabel: str(),
    sizeBytes: int(),
    accessPatternScore: dbl(),
    cacheHitRate: dbl(),
    repositoryAnchorId: str(),
    canonicalTargetId: str(),
    ontologyVerificationState: str(),
    validationDigest: { type: "string" as const, sharedPropertyType: sptValidationDigest },
    executionMode: { type: "string" as const, sharedPropertyType: sptExecutionMode },
    egressPermitted: { type: "boolean" as const, sharedPropertyType: sptEgressPermitted },
    governanceStatus: { type: "string" as const, sharedPropertyType: sptGovernanceStatus },
    createdAt: ts(),
    updatedAt: ts(),
  },
});

export const objComputeTile = defineObject({
  apiName: "ComputeTile",
  displayName: "Compute Tile",
  pluralDisplayName: "Compute Tiles",
  description: "A heterogeneous computing tile in the Tamaki architecture representing a processing unit with specific capabilities.",
  primaryKeyPropertyApiName: "entityId",
  titlePropertyApiName: "entityId",
  implementsInterfaces: interfaceMapping,
  properties: {
    entityId: str(),
    tileLabel: str(),
    energyConsumptionWatts: dbl(),
    networkDegree: int(),
    isActive: bool(),
    repositoryAnchorId: str(),
    canonicalTargetId: str(),
    ontologyVerificationState: str(),
    validationDigest: { type: "string" as const, sharedPropertyType: sptValidationDigest },
    executionMode: { type: "string" as const, sharedPropertyType: sptExecutionMode },
    egressPermitted: { type: "boolean" as const, sharedPropertyType: sptEgressPermitted },
    governanceStatus: { type: "string" as const, sharedPropertyType: sptGovernanceStatus },
    createdAt: ts(),
    updatedAt: ts(),
  },
});

export const objAcademicPaper = defineObject({
  apiName: "AcademicPaper",
  displayName: "Academic Paper",
  pluralDisplayName: "Academic Papers",
  description: "An academic publication artifact associated with the Tamaki system, including arxiv submissions and references.",
  primaryKeyPropertyApiName: "entityId",
  titlePropertyApiName: "entityId",
  implementsInterfaces: interfaceMapping,
  properties: {
    entityId: str(),
    paperTitle: str(),
    submissionStatus: str(),
    referenceCount: int(),
    lastUpdated: ts(),
    repositoryAnchorId: str(),
    canonicalTargetId: str(),
    ontologyVerificationState: str(),
    validationDigest: { type: "string" as const, sharedPropertyType: sptValidationDigest },
    executionMode: { type: "string" as const, sharedPropertyType: sptExecutionMode },
    egressPermitted: { type: "boolean" as const, sharedPropertyType: sptEgressPermitted },
    governanceStatus: { type: "string" as const, sharedPropertyType: sptGovernanceStatus },
    createdAt: ts(),
    updatedAt: ts(),
  },
});

export const objBenchmarkSuite = defineObject({
  apiName: "BenchmarkSuite",
  displayName: "Benchmark Suite",
  pluralDisplayName: "Benchmark Suites",
  description: "A collection of performance benchmarks measuring Tamaki system components against baseline metrics.",
  primaryKeyPropertyApiName: "entityId",
  titlePropertyApiName: "entityId",
  implementsInterfaces: interfaceMapping,
  properties: {
    entityId: str(),
    suiteName: str(),
    totalTests: int(),
    performanceImprovementFactor: dbl(),
    lastRun: ts(),
    repositoryAnchorId: str(),
    canonicalTargetId: str(),
    ontologyVerificationState: str(),
    validationDigest: { type: "string" as const, sharedPropertyType: sptValidationDigest },
    executionMode: { type: "string" as const, sharedPropertyType: sptExecutionMode },
    egressPermitted: { type: "boolean" as const, sharedPropertyType: sptEgressPermitted },
    governanceStatus: { type: "string" as const, sharedPropertyType: sptGovernanceStatus },
    createdAt: ts(),
    updatedAt: ts(),
  },
});

export const linkContainsCrate = defineLink({
  apiName: "containsCrate",
  one: {
    object: objTamakiCrate,
    metadata: {
      apiName: "dagTasks",
      displayName: "dagTasks",
      pluralDisplayName: "dagTasks",
      visibility: "NORMAL",
    },
  },
  toMany: {
    object: objDagTask,
    metadata: {
      apiName: "parentCrate",
      displayName: "parentCrate",
      pluralDisplayName: "parentCrate",
      visibility: "NORMAL",
    },
  },
  manyForeignKeyProperty: "entityId",
});

export const linkAllocatesMemory = defineLink({
  apiName: "allocatesMemory",
  one: {
    object: objComputeTile,
    metadata: {
      apiName: "memoryRegions",
      displayName: "memoryRegions",
      pluralDisplayName: "memoryRegions",
      visibility: "NORMAL",
    },
  },
  toMany: {
    object: objMemoryRegion,
    metadata: {
      apiName: "allocatingTile",
      displayName: "allocatingTile",
      pluralDisplayName: "allocatingTile",
      visibility: "NORMAL",
    },
  },
  manyForeignKeyProperty: "entityId",
});

export const linkBenchmarksComponent = defineLink({
  apiName: "benchmarksComponent",
  one: {
    object: objBenchmarkSuite,
    metadata: {
      apiName: "benchmarkedCrates",
      displayName: "benchmarkedCrates",
      pluralDisplayName: "benchmarkedCrates",
      visibility: "NORMAL",
    },
  },
  toMany: {
    object: objTamakiCrate,
    metadata: {
      apiName: "benchmarkSuite",
      displayName: "benchmarkSuite",
      pluralDisplayName: "benchmarkSuite",
      visibility: "NORMAL",
    },
  },
  manyForeignKeyProperty: "entityId",
});

export const linkDocumentsSystem = defineLink({
  apiName: "documentsSystem",
  one: {
    object: objAcademicPaper,
    metadata: {
      apiName: "documentedCrates",
      displayName: "documentedCrates",
      pluralDisplayName: "documentedCrates",
      visibility: "NORMAL",
    },
  },
  toMany: {
    object: objTamakiCrate,
    metadata: {
      apiName: "documentingPaper",
      displayName: "documentingPaper",
      pluralDisplayName: "documentingPaper",
      visibility: "NORMAL",
    },
  },
  manyForeignKeyProperty: "entityId",
});

export const linkSchedulesTask = defineLink({
  apiName: "schedulesTask",
  one: {
    object: objComputeTile,
    metadata: {
      apiName: "scheduledTasks",
      displayName: "scheduledTasks",
      pluralDisplayName: "scheduledTasks",
      visibility: "NORMAL",
    },
  },
  toMany: {
    object: objDagTask,
    metadata: {
      apiName: "schedulingTile",
      displayName: "schedulingTile",
      pluralDisplayName: "schedulingTile",
      visibility: "NORMAL",
    },
  },
  manyForeignKeyProperty: "entityId",
});

export const linkToRepositoryAnchor = defineLink({
  apiName: "tamakiVmOntologyToRepositoryAnchor",
  one: {
    object: extRepositoryAnchor as unknown as ObjectType,
    metadata: {
      apiName: "tamakiVmOntologyGovernedRecords",
      displayName: "tamakiVmOntologyGovernedRecords",
      pluralDisplayName: "tamakiVmOntologyGovernedRecords",
      visibility: "NORMAL",
    },
  },
  toMany: {
    object: objTamakiCrate,
    metadata: {
      apiName: "repositoryAnchor",
      displayName: "repositoryAnchor",
      pluralDisplayName: "repositoryAnchor",
      visibility: "NORMAL",
    },
  },
  manyForeignKeyProperty: "repositoryAnchorId",
});

export const linkToCanonicalParent = defineLink({
  apiName: "tamakiVmOntologyToCanonicalParent",
  one: {
    object: extCanonicalParent as unknown as ObjectType,
    metadata: {
      apiName: "tamakiVmOntologyDomainItems",
      displayName: "tamakiVmOntologyDomainItems",
      pluralDisplayName: "tamakiVmOntologyDomainItems",
      visibility: "NORMAL",
    },
  },
  toMany: {
    object: objTamakiCrate,
    metadata: {
      apiName: "canonicalDomain",
      displayName: "canonicalDomain",
      pluralDisplayName: "canonicalDomain",
      visibility: "NORMAL",
    },
  },
  manyForeignKeyProperty: "canonicalTargetId",
});

export const actionRegisterNewCrate = defineCreateObjectAction({
  objectType: objTamakiCrate,
  apiName: "register-new-crate",
  displayName: "Register New Crate",
  description: "Register a new Rust crate within the Tamaki workspace ontology.",
  status: "active",
  parameterConfiguration: {
    entityId: reqStr(),
    crateName: reqStr(),
    edition: reqStr(),
    hasBenchmarks: reqBool(),
    egressPermitted: reqBool(),
    executionMode: reqChoice(["VALIDATE_ONLY", "VALIDATE_AND_EXECUTE"]),
    validationDigest: reqStr(),
    governanceStatus: reqChoice(["admitted", "passed", "recorded", "blocked"]),
    createdAt: reqTs(),
  },
});

export const actionUpdateDagTaskStatus = defineCreateObjectAction({
  objectType: objDagTask,
  apiName: "update-dag-task-status",
  displayName: "Update DAG Task Status",
  description: "Update the execution status and memoization flag of a DAG task.",
  status: "active",
  parameterConfiguration: {
    entityId: reqStr(),
    taskLabel: reqStr(),
    executionTimeMicroseconds: reqDbl(),
    dependencyCount: reqInt(),
    egressPermitted: reqBool(),
    executionMode: reqChoice(["VALIDATE_ONLY", "VALIDATE_AND_EXECUTE"]),
    validationDigest: reqStr(),
    governanceStatus: reqChoice(["admitted", "passed", "recorded", "blocked"]),
    createdAt: reqTs(),
  },
});

export const actionProvisionMemoryRegion = defineCreateObjectAction({
  objectType: objMemoryRegion,
  apiName: "provision-memory-region",
  displayName: "Provision Memory Region",
  description: "Create or resize a memory region with access-pattern-aware allocation.",
  status: "active",
  parameterConfiguration: {
    entityId: reqStr(),
    regionLabel: reqStr(),
    sizeBytes: reqInt(),
    accessPatternScore: reqDbl(),
    egressPermitted: reqBool(),
    executionMode: reqChoice(["VALIDATE_ONLY", "VALIDATE_AND_EXECUTE"]),
    validationDigest: reqStr(),
    governanceStatus: reqChoice(["admitted", "passed", "recorded", "blocked"]),
    createdAt: reqTs(),
  },
});

export const actionActivateComputeTile = defineCreateObjectAction({
  objectType: objComputeTile,
  apiName: "activate-compute-tile",
  displayName: "Activate Compute Tile",
  description: "Activate a heterogeneous compute tile and assign it to the small-world network.",
  status: "active",
  parameterConfiguration: {
    entityId: reqStr(),
    tileLabel: reqStr(),
    energyConsumptionWatts: reqDbl(),
    networkDegree: reqInt(),
    egressPermitted: reqBool(),
    executionMode: reqChoice(["VALIDATE_ONLY", "VALIDATE_AND_EXECUTE"]),
    validationDigest: reqStr(),
    governanceStatus: reqChoice(["admitted", "passed", "recorded", "blocked"]),
    createdAt: reqTs(),
  },
});

export const actionSubmitAcademicPaper = defineCreateObjectAction({
  objectType: objAcademicPaper,
  apiName: "submit-academic-paper",
  displayName: "Submit Academic Paper",
  description: "Update the submission status of an academic paper artifact.",
  status: "active",
  parameterConfiguration: {
    entityId: reqStr(),
    paperTitle: reqStr(),
    submissionStatus: reqStr(),
    referenceCount: reqInt(),
    egressPermitted: reqBool(),
    executionMode: reqChoice(["VALIDATE_ONLY", "VALIDATE_AND_EXECUTE"]),
    validationDigest: reqStr(),
    governanceStatus: reqChoice(["admitted", "passed", "recorded", "blocked"]),
    createdAt: reqTs(),
  },
});

export const actionRunBenchmarkSuite = defineCreateObjectAction({
  objectType: objBenchmarkSuite,
  apiName: "run-benchmark-suite",
  displayName: "Run Benchmark Suite",
  description: "Execute a benchmark suite and record performance improvement metrics.",
  status: "active",
  parameterConfiguration: {
    entityId: reqStr(),
    suiteName: reqStr(),
    totalTests: reqInt(),
    performanceImprovementFactor: reqDbl(),
    egressPermitted: reqBool(),
    executionMode: reqChoice(["VALIDATE_ONLY", "VALIDATE_AND_EXECUTE"]),
    validationDigest: reqStr(),
    governanceStatus: reqChoice(["admitted", "passed", "recorded", "blocked"]),
    createdAt: reqTs(),
  },
});
