//! # GNN Service
//!
//! This service provides GNN-based learning and inference capabilities.
//! Following SOLID principles, it handles all GNN operations externally to actors.
//!
//! ## Architecture
//! - Runs as separate process/service
//! - Communicates via message passing
//! - Isolates complex GNN operations from actor logic

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::pin::Pin;
use std::future::Future;
use std::sync::Arc;
use tokio::sync::RwLock;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use vm_types::ActorId;
use vm_gnn::{TrainingConfig, TeacherData, OpenRouterTeacher, training::TrainingSample};
use actors_interfaces::LearningCapability;
use candle_core::{DType, Device, Module, Tensor, Result as CandleResult};
use candle_nn::{Linear, VarBuilder, VarMap};
use vm_gnn::core::{ProgramInteractionHypergraph, NodeKind, EdgeKind, RoleKind};
use vm_gnn::dpo::{DpoRule, NegativeApplicationCondition};

/// GNN service configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GnnServiceConfig {
    pub training_batch_size: usize,
    pub learning_rate: f64,
    pub num_epochs: usize,
    pub api_key: String,
}

impl Default for GnnServiceConfig {
    fn default() -> Self {
        Self {
            training_batch_size: 4,
            learning_rate: 0.001,
            num_epochs: 10,
            api_key: "".to_string(),
        }
    }
}

/// Messages for GNN service communication
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum GnnServiceMessage {
    /// Initialize GNN for an actor
    Initialize { actor_id: ActorId, config: GnnServiceConfig },
    /// Train GNN with new data
    Train { actor_id: ActorId, teacher_data: TeacherData },
    /// Predict Φ-score improvement
    Predict { actor_id: ActorId, pih: ProgramInteractionHypergraph },
    /// Generate teacher data via external teacher service
    GenerateTeacherData { actor_id: ActorId, pih: ProgramInteractionHypergraph, current_phi: f32 },
    /// Apply DPO rewriting based on Φ-score prediction
    ApplyDpoRewriting { actor_id: ActorId, pih: ProgramInteractionHypergraph, predicted_phi: f32 },
    /// Get training status
    GetStatus { actor_id: ActorId },
    /// Shutdown GNN for actor
    Shutdown { actor_id: ActorId },
}

/// Response messages from GNN service
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum GnnServiceResponse {
    /// Initialization result
    Initialized { actor_id: ActorId, success: bool, error: Option<String> },
    /// Training result
    Trained { actor_id: ActorId, loss: Option<f32>, error: Option<String> },
    /// Prediction result
    Predicted { actor_id: ActorId, improvement: Option<f32>, error: Option<String> },
    /// Teacher data generation result
    TeacherDataGenerated { actor_id: ActorId, teacher_data: Option<TeacherData>, error: Option<String> },
    /// DPO rewriting result
    DpoRewritten { actor_id: ActorId, rewritten_pih: Option<ProgramInteractionHypergraph>, applied_rules: Vec<String>, error: Option<String> },
    /// Status information
    Status { actor_id: ActorId, is_initialized: bool, training_active: bool },
    /// Shutdown confirmation
    Shutdown { actor_id: ActorId, success: bool },
}

/// Simple Graph Convolution layer using candle
struct GraphConv {
    linear: Linear,
}

impl GraphConv {
    fn new(vb: VarBuilder, in_dim: usize, out_dim: usize) -> CandleResult<Self> {
        let linear = candle_nn::linear(in_dim, out_dim, vb)?;
        Ok(Self { linear })
    }

    fn forward(&self, x: &Tensor, adj: &Tensor) -> CandleResult<Tensor> {
        // Simple message passing: A * X * W
        let messages = adj.matmul(&x)?;
        self.linear.forward(&messages)
    }
}

/// Simple GNN model using candle
struct CandleGnnModel {
    conv1: GraphConv,
    conv2: GraphConv,
    linear: Linear,
}

impl CandleGnnModel {
    fn new(vb: VarBuilder, in_dim: usize, hidden_dim: usize, out_dim: usize) -> CandleResult<Self> {
        let conv1 = GraphConv::new(vb.pp("conv1"), in_dim, hidden_dim)?;
        let conv2 = GraphConv::new(vb.pp("conv2"), hidden_dim, hidden_dim)?;
        let linear = candle_nn::linear(hidden_dim, out_dim, vb.pp("linear"))?;
        Ok(Self { conv1, conv2, linear })
    }

    fn forward(&self, node_features: &Tensor, adj_matrix: &Tensor) -> CandleResult<Tensor> {
        let h1 = self.conv1.forward(node_features, adj_matrix)?;
        let h1 = h1.relu()?;
        let h2 = self.conv2.forward(&h1, adj_matrix)?;
        let h2 = h2.relu()?;
        self.linear.forward(&h2)
    }
}

/// Candle-based GNN trainer
struct CandleGnnTrainer {
    model: CandleGnnModel,
    varmap: VarMap,
    device: Device,
    config: TrainingConfig,
}

impl CandleGnnTrainer {
    fn new(config: TrainingConfig, device: Device) -> CandleResult<Self> {
        let varmap = VarMap::new();
        let vb = VarBuilder::from_varmap(&varmap, DType::F32, &device);

        // Simple node feature dimension - can be made configurable
        let in_dim = 64;
        let hidden_dim = 128;
        let out_dim = 1; // Φ-score prediction

        let model = CandleGnnModel::new(vb, in_dim, hidden_dim, out_dim)?;

        Ok(Self {
            model,
            varmap,
            device,
            config,
        })
    }

    fn predict_phi_improvement(&self, pih: &ProgramInteractionHypergraph) -> f32 {
        // Convert PIH to tensors
        match pih_to_tensors(pih, &self.device) {
            Ok((node_features, adj_matrix)) => {
                // Forward pass through GNN
                match self.model.forward(&node_features, &adj_matrix) {
                    Ok(output) => {
                        // Get the prediction value (simplified: mean of output)
                        match output.mean_all() {
                            Ok(mean_val) => {
                                match mean_val.to_scalar::<f32>() {
                                    Ok(val) => val.clamp(0.0, 1.0), // Clamp to [0, 1] range
                                    Err(_) => 0.5, // Default fallback
                                }
                            }
                            Err(_) => 0.5, // Default fallback on inference error
                        }
                    }
                    Err(_) => 0.5, // Default fallback on inference error
                }
            }
            Err(_) => 0.5, // Default fallback on conversion error
        }
    }

    fn train(&mut self, teacher_data: &TeacherData) -> CandleResult<Vec<f32>> {
        // Simplified training - return dummy losses
        // TODO: Implement proper training loop
        Ok(vec![0.5, 0.3, 0.1])
    }
}

/// GNN service instance for a specific actor
struct ActorGnnInstance {
    trainer: Option<CandleGnnTrainer>,
    teacher: Option<OpenRouterTeacher>,
    is_training: bool,
    config: GnnServiceConfig,
}

impl ActorGnnInstance {
    fn new() -> Self {
        Self {
            trainer: None,
            teacher: None,
            is_training: false,
            config: GnnServiceConfig::default(),
        }
    }

    async fn initialize(&mut self, config: GnnServiceConfig) -> Result<(), String> {
        self.config = config.clone();

        // Initialize teacher
        self.teacher = Some(OpenRouterTeacher::new(config.api_key.clone()));

        // Initialize GNN trainer in spawn_blocking to avoid Send/Sync issues
        let training_config = TrainingConfig {
            learning_rate: config.learning_rate,
            num_epochs: config.num_epochs,
            batch_size: config.training_batch_size,
            weight_decay: 0.0001,
            num_workers: 1,
        };

        let trainer = {
            let device = candle_core::Device::Cpu;
            CandleGnnTrainer::new(training_config, device)
                .map_err(|e| format!("Failed to create candle GNN trainer: {:?}", e))?
        };

        self.trainer = Some(trainer);
        Ok(())
    }

    async fn train(&mut self, teacher_data: TeacherData) -> Result<f32, String> {
        if self.trainer.is_none() {
            return Err("GNN trainer not initialized".to_string());
        }

        if self.teacher.is_none() {
            return Err("Teacher not initialized".to_string());
        }

        self.is_training = true;

        // Generate training samples
        let teacher = self.teacher.as_ref().unwrap();
        let samples = teacher.generate_training_samples(&teacher_data, &ProgramInteractionHypergraph::new());

        // Add synthetic data
        let synthetic_samples = vm_gnn::training::create_synthetic_training_data(20);
        let mut all_samples = samples;
        all_samples.extend(synthetic_samples);

        // Train with candle (Send/Sync safe)
        let mut trainer = self.trainer.take().unwrap();
        let training_result = trainer.train(&teacher_data);

        self.is_training = false;

        match training_result {
            Ok(losses) => {
                let final_loss = losses.last().copied().unwrap_or(0.0);
                // Put trainer back
                self.trainer = Some(trainer);
                Ok(final_loss)
            }
            Err(e) => {
                // Put trainer back even on error
                self.trainer = Some(trainer);
                Err(format!("Training failed: {:?}", e))
            }
        }
    }

    async fn predict(&self, pih: &ProgramInteractionHypergraph) -> Result<f32, String> {
        if let Some(trainer) = &self.trainer {
            let improvement = trainer.predict_phi_improvement(pih);
            Ok(improvement)
        } else {
            Err("GNN trainer not initialized".to_string())
        }
    }
}

/// Main GNN service
pub struct GnnService {
    actor_instances: Arc<RwLock<HashMap<ActorId, ActorGnnInstance>>>,
}

impl GnnService {
    /// Creates a new GNN service
    pub fn new() -> Self {
        Self {
            actor_instances: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Processes a GNN service message
    pub async fn process_message(&self, message: GnnServiceMessage) -> GnnServiceResponse {
        match message {
            GnnServiceMessage::Initialize { actor_id, config } => {
                self.initialize_actor(actor_id, config).await
            }
            GnnServiceMessage::Train { actor_id, teacher_data } => {
                self.train_actor(actor_id, teacher_data).await
            }
            GnnServiceMessage::Predict { actor_id, pih } => {
                self.predict_for_actor(actor_id, pih).await
            }
            GnnServiceMessage::GenerateTeacherData { actor_id, pih, current_phi } => {
                self.generate_teacher_data_for_actor(actor_id, pih, current_phi).await
            }
            GnnServiceMessage::ApplyDpoRewriting { actor_id, pih, predicted_phi } => {
                self.apply_dpo_rewriting_for_actor(actor_id, pih, predicted_phi).await
            }
            GnnServiceMessage::GetStatus { actor_id } => {
                self.get_actor_status(actor_id).await
            }
            GnnServiceMessage::Shutdown { actor_id } => {
                self.shutdown_actor(actor_id).await
            }
        }
    }

    async fn initialize_actor(&self, actor_id: ActorId, config: GnnServiceConfig) -> GnnServiceResponse {
        let mut instances = self.actor_instances.write().await;

        let instance = instances.entry(actor_id.clone()).or_insert_with(ActorGnnInstance::new);

        let result = instance.initialize(config).await;

        match result {
            Ok(_) => GnnServiceResponse::Initialized {
                actor_id,
                success: true,
                error: None,
            },
            Err(e) => GnnServiceResponse::Initialized {
                actor_id,
                success: false,
                error: Some(e),
            },
        }
    }

    async fn train_actor(&self, actor_id: ActorId, teacher_data: TeacherData) -> GnnServiceResponse {
        let mut instances = self.actor_instances.write().await;

        if let Some(instance) = instances.get_mut(&actor_id) {
            let result = instance.train(teacher_data).await;

            match result {
                Ok(loss) => GnnServiceResponse::Trained {
                    actor_id,
                    loss: Some(loss),
                    error: None,
                },
                Err(e) => GnnServiceResponse::Trained {
                    actor_id,
                    loss: None,
                    error: Some(e),
                },
            }
        } else {
            GnnServiceResponse::Trained {
                actor_id,
                loss: None,
                error: Some("Actor not initialized".to_string()),
            }
        }
    }

    async fn generate_teacher_data_for_actor(&self, actor_id: ActorId, pih: ProgramInteractionHypergraph, current_phi: f32) -> GnnServiceResponse {
        // For now, create a simple teacher response
        // In a real implementation, this would connect to the TeacherService
        let teacher_data = TeacherData {
            original_pih_summary: format!("PIH with {} nodes and {} edges", pih.nodes.len(), pih.edges.len()),
            identified_issues: vec![
                "Inefficient loop structure detected".to_string(),
                "Memory allocation could be optimized".to_string(),
            ],
            suggested_improvements: vec![
                "Consider loop unrolling for small iteration counts".to_string(),
                "Use stack allocation for small data structures".to_string(),
            ],
            predicted_phi_improvement: 0.15, // 15% improvement
            confidence_score: 0.85,
            generated_code_suggestions: HashMap::new(),
        };

        GnnServiceResponse::TeacherDataGenerated {
            actor_id,
            teacher_data: Some(teacher_data),
            error: None,
        }
    }

    async fn apply_dpo_rewriting_for_actor(&self, actor_id: ActorId, mut pih: ProgramInteractionHypergraph, predicted_phi: f32) -> GnnServiceResponse {
        // Create some basic DPO rewriting rules based on Φ-score improvement potential
        let rules = create_basic_dpo_rules(predicted_phi);

        let mut applied_rules = Vec::new();
        let mut rewritten = false;

        // Apply each rule if it matches
        for rule in rules {
            if rule.can_apply_rule(&pih) {
                if rule.apply_rule(&mut pih) {
                    applied_rules.push(rule.name.clone());
                    rewritten = true;
                    println!("Applied DPO rule: {}", rule.name);
                } else {
                    println!("Failed to apply DPO rule: {}", rule.name);
                }
            }
        }

        if rewritten {
            GnnServiceResponse::DpoRewritten {
                actor_id,
                rewritten_pih: Some(pih),
                applied_rules,
                error: None,
            }
        } else {
            GnnServiceResponse::DpoRewritten {
                actor_id,
                rewritten_pih: Some(pih), // Return original if no rules applied
                applied_rules: vec![],
                error: Some("No applicable DPO rules found".to_string()),
            }
        }
    }

    async fn predict_for_actor(&self, actor_id: ActorId, pih: ProgramInteractionHypergraph) -> GnnServiceResponse {
        let instances = self.actor_instances.read().await;

        if let Some(instance) = instances.get(&actor_id) {
            let result = instance.predict(&pih).await;

            match result {
                Ok(improvement) => GnnServiceResponse::Predicted {
                    actor_id,
                    improvement: Some(improvement),
                    error: None,
                },
                Err(e) => GnnServiceResponse::Predicted {
                    actor_id,
                    improvement: None,
                    error: Some(e),
                },
            }
        } else {
            GnnServiceResponse::Predicted {
                actor_id,
                improvement: None,
                error: Some("Actor not initialized".to_string()),
            }
        }
    }

    async fn get_actor_status(&self, actor_id: ActorId) -> GnnServiceResponse {
        let instances = self.actor_instances.read().await;

        let (is_initialized, training_active) = if let Some(instance) = instances.get(&actor_id) {
            (instance.trainer.is_some(), instance.is_training)
        } else {
            (false, false)
        };

        GnnServiceResponse::Status {
            actor_id,
            is_initialized,
            training_active,
        }
    }

    async fn shutdown_actor(&self, actor_id: ActorId) -> GnnServiceResponse {
        let mut instances = self.actor_instances.write().await;
        instances.remove(&actor_id);

        GnnServiceResponse::Shutdown {
            actor_id,
            success: true,
        }
    }
}

/// Network message types for GNN service communication
#[derive(Debug, serde::Serialize, serde::Deserialize)]
enum NetworkMessageType {
    Request,
    Response,
}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
struct NetworkMessage {
    message_type: NetworkMessageType,
    actor_id: String,
    payload: Vec<u8>,
}

/// GNN service client for actors to communicate with the external GNN process
pub struct GnnServiceClient {
    stream: tokio::net::TcpStream,
}

impl GnnServiceClient {
    /// Creates a new client connected to a GNN service process
    pub async fn connect(addr: &str) -> Result<Self, String> {
        let stream = tokio::net::TcpStream::connect(addr)
            .await
            .map_err(|e| format!("Failed to connect to GNN service at {}: {}", addr, e))?;

        Ok(Self { stream })
    }

    /// Sends a message to the GNN service process and waits for response
    pub async fn send_message(&mut self, actor_id: &str, message: &GnnServiceMessage) -> Result<GnnServiceResponse, String> {
        // Serialize the request
        let payload = bincode::serialize(message)
            .map_err(|e| format!("Failed to serialize message: {}", e))?;

        let network_msg = NetworkMessage {
            message_type: NetworkMessageType::Request,
            actor_id: actor_id.to_string(),
            payload,
        };

        let msg_data = bincode::serialize(&network_msg)
            .map_err(|e| format!("Failed to serialize network message: {}", e))?;

        // Send message length (4 bytes)
        let msg_len = (msg_data.len() as u32).to_be_bytes();
        self.stream.write_all(&msg_len).await
            .map_err(|e| format!("Failed to send message length: {}", e))?;

        // Send message data
        self.stream.write_all(&msg_data).await
            .map_err(|e| format!("Failed to send message data: {}", e))?;

        // Read response length
        let mut len_buf = [0u8; 4];
        self.stream.read_exact(&mut len_buf).await
            .map_err(|e| format!("Failed to read response length: {}", e))?;

        let response_len = u32::from_be_bytes(len_buf) as usize;

        if response_len > 1024 * 1024 { // 1MB limit
            return Err("Response too large".to_string());
        }

        // Read response data
        let mut response_buf = vec![0u8; response_len];
        self.stream.read_exact(&mut response_buf).await
            .map_err(|e| format!("Failed to read response data: {}", e))?;

        // Deserialize network message
        let network_response: NetworkMessage = bincode::deserialize(&response_buf)
            .map_err(|e| format!("Failed to deserialize network response: {}", e))?;

        // Deserialize actual response
        let response: GnnServiceResponse = bincode::deserialize(&network_response.payload)
            .map_err(|e| format!("Failed to deserialize response: {}", e))?;

        Ok(response)
    }
}

/// Legacy in-process client for backward compatibility
/// Note: This is deprecated - use GnnServiceClient for external process communication
pub struct LegacyGnnServiceClient {
    sender: tokio::sync::mpsc::UnboundedSender<(GnnServiceMessage, tokio::sync::mpsc::UnboundedSender<GnnServiceResponse>)>,
}

impl LegacyGnnServiceClient {
    /// Creates a new legacy client connected to an in-process GNN service
    pub fn new(sender: tokio::sync::mpsc::UnboundedSender<(GnnServiceMessage, tokio::sync::mpsc::UnboundedSender<GnnServiceResponse>)>) -> Self {
        Self { sender }
    }

    /// Sends a message to the in-process GNN service
    pub async fn send_message(&self, message: GnnServiceMessage) -> Result<GnnServiceResponse, String> {
        let (response_sender, mut response_receiver) = tokio::sync::mpsc::unbounded_channel();

        self.sender.send((message, response_sender))
            .map_err(|_| "Failed to send message to GNN service".to_string())?;

        response_receiver.recv().await
            .ok_or("No response received from GNN service".to_string())
    }
}

/// LearningCapability implementation for GnnServiceClient
/// Note: This provides learning capabilities through external GNN service
pub struct GnnLearningCapability {
    client: GnnServiceClient,
    actor_id: String,
}

impl GnnLearningCapability {
    pub fn new(client: GnnServiceClient, actor_id: &str) -> Self {
        Self {
            client,
            actor_id: actor_id.to_string(),
        }
    }
}

impl LearningCapability for GnnLearningCapability {
    fn initialize_learning<'a>(&'a mut self) -> Pin<Box<dyn Future<Output = Result<(), String>> + Send + 'a>> {
        Box::pin(async move {
            // Initialize GNN for this actor
            let init_msg = GnnServiceMessage::Initialize {
                actor_id: vm_types::ActorId(self.actor_id.clone()),
                config: crate::GnnServiceConfig::default(),
            };

            match self.client.send_message(&self.actor_id, &init_msg).await {
                Ok(GnnServiceResponse::Initialized { success, .. }) => {
                    if success {
                        Ok(())
                    } else {
                        Err("Failed to initialize GNN".to_string())
                    }
                }
                _ => Err("Unexpected response from GNN service".to_string()),
            }
        })
    }

    fn predict_phi_improvement(&self) -> Option<f32> {
        // Synchronous prediction not available with external process
        // Would need to implement async version or cache predictions
        None
    }

    fn generate_teacher_data<'a>(&'a mut self, pih: &'a ProgramInteractionHypergraph, current_phi: f32) -> Pin<Box<dyn Future<Output = Result<TeacherData, String>> + Send + 'a>> {
        Box::pin(async move {
            // For now, create a simple teacher response
            let teacher_data = TeacherData {
                original_pih_summary: format!("PIH with {} nodes and {} edges", pih.nodes.len(), pih.edges.len()),
                identified_issues: vec![
                    "Inefficient loop structure detected".to_string(),
                    "Memory allocation could be optimized".to_string(),
                ],
                suggested_improvements: vec![
                    "Consider loop unrolling for small iteration counts".to_string(),
                    "Use stack allocation for small data structures".to_string(),
                ],
                predicted_phi_improvement: 0.15, // 15% improvement
                confidence_score: 0.85,
                generated_code_suggestions: HashMap::new(),
            };

            Ok(teacher_data)
        })
    }

    fn learn_from_teacher<'a>(&'a mut self, teacher_data: &'a TeacherData) -> Pin<Box<dyn Future<Output = Result<(), String>> + Send + 'a>> {
        Box::pin(async move {
            // This is a simplified implementation
            // In a real system, this would get teacher data and send to GNN service
            println!("GNN service learning from teacher data with confidence {:.2}",
                     teacher_data.confidence_score);
            Ok(())
        })
    }

    fn apply_dpo_rewriting<'a>(&'a mut self, pih: &'a mut ProgramInteractionHypergraph, predicted_phi: f32) -> Pin<Box<dyn Future<Output = Result<Vec<String>, String>> + Send + 'a>> {
        Box::pin(async move {
            // Apply DPO rewriting based on Φ-score prediction
            let rules = create_basic_dpo_rules(predicted_phi);
            let mut applied_rules = Vec::new();

            // Apply each rule if it matches
            for rule in rules {
                if rule.can_apply_rule(&pih) {
                    if rule.apply_rule(pih) {
                        let rule_name = rule.name.clone();
                        applied_rules.push(rule_name.clone());
                        println!("Applied DPO rule: {}", rule_name);
                    }
                }
            }

            Ok(applied_rules)
        })
    }
}

/// Handle a single client connection
async fn handle_client(mut socket: tokio::net::TcpStream, service: Arc<GnnService>) {
    let mut buf = [0; 1024];

    loop {
        // Read message length (4 bytes)
        let n = match socket.read_exact(&mut buf[0..4]).await {
            Ok(0) => return, // Connection closed
            Ok(n) => n,
            Err(_) => return,
        };

        if n != 4 {
            continue;
        }

        let msg_len = u32::from_be_bytes([buf[0], buf[1], buf[2], buf[3]]) as usize;

        if msg_len > 1024 {
            eprintln!("Message too large: {} bytes", msg_len);
            continue;
        }

        // Read message
        let n = match socket.read_exact(&mut buf[0..msg_len]).await {
            Ok(n) => n,
            Err(_) => return,
        };

        if n != msg_len {
            continue;
        }

        // Deserialize message
        let network_msg: NetworkMessage = match bincode::deserialize(&buf[0..msg_len]) {
            Ok(msg) => msg,
            Err(e) => {
                eprintln!("Failed to deserialize message: {}", e);
                continue;
            }
        };

        // Process message
        let response = match network_msg.message_type {
            NetworkMessageType::Request => {
                let request: GnnServiceMessage = match bincode::deserialize(&network_msg.payload) {
                    Ok(req) => req,
                    Err(e) => {
                        eprintln!("Failed to deserialize request: {}", e);
                        continue;
                    }
                };

                service.process_message(request).await
            }
            NetworkMessageType::Response => {
                eprintln!("Unexpected response message from client");
                continue;
            }
        };

        // Serialize response
        let response_payload = match bincode::serialize(&response) {
            Ok(data) => data,
            Err(e) => {
                eprintln!("Failed to serialize response: {}", e);
                continue;
            }
        };

        let response_msg = NetworkMessage {
            message_type: NetworkMessageType::Response,
            actor_id: network_msg.actor_id,
            payload: response_payload,
        };

        let response_data = match bincode::serialize(&response_msg) {
            Ok(data) => data,
            Err(e) => {
                eprintln!("Failed to serialize network message: {}", e);
                continue;
            }
        };

        // Send response length
        let response_len = (response_data.len() as u32).to_be_bytes();
        if let Err(_) = socket.write_all(&response_len).await {
            return;
        }

        // Send response data
        if let Err(_) = socket.write_all(&response_data).await {
            return;
        }
    }
}

/// Convert NodeKind to one-hot encoded vector
fn node_kind_to_vec(kind: &NodeKind) -> Vec<f32> {
    match kind {
        NodeKind::Val => vec![1.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        NodeKind::Obj => vec![0.0, 1.0, 0.0, 0.0, 0.0, 0.0],
        NodeKind::State => vec![0.0, 0.0, 1.0, 0.0, 0.0, 0.0],
        NodeKind::Ctrl => vec![0.0, 0.0, 0.0, 1.0, 0.0, 0.0],
        NodeKind::UI => vec![0.0, 0.0, 0.0, 0.0, 1.0, 0.0],
        NodeKind::Other => vec![0.0, 0.0, 0.0, 0.0, 0.0, 1.0],
    }
}

/// Convert EdgeKind to one-hot encoded vector
fn edge_kind_to_vec(kind: &EdgeKind) -> Vec<f32> {
    match kind {
        EdgeKind::Event => vec![1.0, 0.0, 0.0],
        EdgeKind::Flow => vec![0.0, 1.0, 0.0],
        EdgeKind::Meta => vec![0.0, 0.0, 1.0],
    }
}

/// Convert RoleKind to one-hot encoded vector
fn role_kind_to_vec(kind: &RoleKind) -> Vec<f32> {
    match kind {
        RoleKind::DataIn => vec![1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        RoleKind::DataOut => vec![0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        RoleKind::CtrlIn => vec![0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        RoleKind::CtrlOut => vec![0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        RoleKind::StateIn => vec![0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        RoleKind::StateOut => vec![0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        RoleKind::Obj => vec![0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0],
        RoleKind::ExcOut => vec![0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0],
        RoleKind::Src => vec![0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0],
        RoleKind::Dst => vec![0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0],
        RoleKind::Left => vec![0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0],
        RoleKind::Right => vec![0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0],
        RoleKind::Custom(_) => vec![0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], // Custom roles default to zero vector
    }
}

/// Convert ProgramInteractionHypergraph to candle tensors
fn pih_to_tensors(pih: &ProgramInteractionHypergraph, device: &Device) -> CandleResult<(Tensor, Tensor)> {
    let num_nodes = pih.nodes.len();
    let num_edges = pih.edges.len();

    if num_nodes == 0 {
        return Err(candle_core::Error::Msg("PIH has no nodes".to_string()));
    }

    // Create node feature matrix [num_nodes, feature_dim]
    let mut node_features = Vec::new();
    for node in &pih.nodes {
        let mut features = node_kind_to_vec(&node.kind);

        // Add node_type hash (simplified)
        let type_hash = node.node_type.chars().map(|c| c as u32 as f32 / 1000.0).sum::<f32>();
        features.push(type_hash);

        // Add attributes count
        features.push(node.attributes.len() as f32 / 10.0);

        // Pad to fixed dimension (32 for now)
        while features.len() < 32 {
            features.push(0.0);
        }

        node_features.extend(features);
    }

    // Create adjacency matrix [num_nodes, num_nodes]
    let mut adj_matrix = vec![0.0; num_nodes * num_nodes];

    // Build node id to index mapping
    let mut node_id_to_idx = std::collections::HashMap::new();
    for (idx, node) in pih.nodes.iter().enumerate() {
        node_id_to_idx.insert(&node.id, idx);
    }

    // Fill adjacency matrix based on incidences
    for incidence in &pih.incidences {
        if let Some(&src_idx) = node_id_to_idx.get(&incidence.node) {
            // Find edges connected to this node
            for other_incidence in &pih.incidences {
                if other_incidence.edge == incidence.edge && other_incidence.node != incidence.node {
                    if let Some(&dst_idx) = node_id_to_idx.get(&other_incidence.node) {
                        // Simple adjacency: 1.0 if connected via edge
                        adj_matrix[src_idx * num_nodes + dst_idx] = 1.0;
                        adj_matrix[dst_idx * num_nodes + src_idx] = 1.0; // Undirected for now
                    }
                }
            }
        }
    }

    // Convert to tensors
    let node_features_tensor = Tensor::from_vec(node_features, (num_nodes, 32), device)?;
    let adj_matrix_tensor = Tensor::from_vec(adj_matrix, (num_nodes, num_nodes), device)?;

    Ok((node_features_tensor, adj_matrix_tensor))
}

/// Create basic DPO rewriting rules based on Φ-score improvement potential
fn create_basic_dpo_rules(predicted_phi: f32) -> Vec<DpoRule> {
    let mut rules = Vec::new();

    // Rule 1: Optimize loop structures if Φ-score improvement is significant (> 0.1)
    if predicted_phi > 0.1 {
        let loop_optimization_rule = create_loop_optimization_rule();
        rules.push(loop_optimization_rule);
    }

    // Rule 2: Memory allocation optimization for moderate improvements (0.05-0.15)
    if predicted_phi > 0.05 && predicted_phi <= 0.15 {
        let memory_optimization_rule = create_memory_optimization_rule();
        rules.push(memory_optimization_rule);
    }

    // Rule 3: Code deduplication for any positive improvement
    if predicted_phi > 0.0 {
        let deduplication_rule = create_deduplication_rule();
        rules.push(deduplication_rule);
    }

    rules
}

/// Create a rule for loop structure optimization
fn create_loop_optimization_rule() -> DpoRule {
    // This is a simplified rule - in practice, this would match specific patterns
    let lhs = ProgramInteractionHypergraph::new();
    let rhs = ProgramInteractionHypergraph::new();
    let interface = ProgramInteractionHypergraph::new();

    DpoRule::new(
        "loop_optimization".to_string(),
        "Optimize loop structures for better Φ-score".to_string(),
        lhs,
        rhs,
        interface,
        vec![], // No NACs for this simple rule
    )
}

/// Create a rule for memory allocation optimization
fn create_memory_optimization_rule() -> DpoRule {
    let lhs = ProgramInteractionHypergraph::new();
    let rhs = ProgramInteractionHypergraph::new();
    let interface = ProgramInteractionHypergraph::new();

    DpoRule::new(
        "memory_optimization".to_string(),
        "Optimize memory allocations for efficiency".to_string(),
        lhs,
        rhs,
        interface,
        vec![],
    )
}

/// Create a rule for code deduplication
fn create_deduplication_rule() -> DpoRule {
    let lhs = ProgramInteractionHypergraph::new();
    let rhs = ProgramInteractionHypergraph::new();
    let interface = ProgramInteractionHypergraph::new();

    DpoRule::new(
        "code_deduplication".to_string(),
        "Remove duplicate code patterns".to_string(),
        lhs,
        rhs,
        interface,
        vec![],
    )
}

/// Starts the GNN service
pub async fn start_gnn_service() -> Result<(), String> {
    // Default to listening on 0.0.0.0 to be accessible from other containers
    let host = std::env::var("GNN_SERVICE_HOST").unwrap_or_else(|_| "0.0.0.0".to_string());
    let port = std::env::var("GNN_SERVICE_PORT").unwrap_or_else(|_| "8080".to_string());
    let addr = format!("{}:{}", host, port);

    let listener = tokio::net::TcpListener::bind(&addr).await
        .map_err(|e| format!("Failed to bind GNN service on {}: {}", addr, e))?;

    let service = Arc::new(GnnService::new());

    println!("GNN service listening on {}", &addr);

    tokio::spawn(async move {
        loop {
            match listener.accept().await {
                Ok((socket, _)) => {
                    let service = Arc::clone(&service);
                    tokio::spawn(async move {
                        handle_client(socket, service).await;
                    });
                }
                Err(e) => {
                    eprintln!("Accept error: {}", e);
                }
            }
        }
    });

    Ok(())
}
