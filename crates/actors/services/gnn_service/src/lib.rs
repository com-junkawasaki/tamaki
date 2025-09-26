//! # GNN Service
//!
//! This service provides GNN-based learning and inference capabilities.
//! Following SOLID principles, it handles all GNN operations externally to actors.
//!
//! ## Architecture
//! - Runs as separate process/service
//! - Communicates via message passing
//! - Isolates complex GNN operations from actor logic

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::{mpsc, RwLock};
use vm_types::{ProgramInteractionHypergraph, ActorId};
use vm_gnn::{GnnTrainer, TrainingConfig, TeacherData, OpenRouterTeacher};
use actors_interfaces::LearningCapability;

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
    /// Status information
    Status { actor_id: ActorId, is_initialized: bool, training_active: bool },
    /// Shutdown confirmation
    Shutdown { actor_id: ActorId, success: bool },
}

/// GNN service instance for a specific actor
struct ActorGnnInstance {
    trainer: Option<GnnTrainer<burn::backend::NdArray>>,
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

            let trainer_result = tokio::task::spawn_blocking(move || {
                use burn_ndarray::NdArray;
                let device = NdArray::default();
                GnnTrainer::new(training_config, device)
            }).await;

        match trainer_result {
            Ok(trainer) => {
                self.trainer = Some(trainer);
                Ok(())
            }
            Err(e) => Err(format!("Failed to initialize GNN trainer: {:?}", e)),
        }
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

        // Train in spawn_blocking
        let trainer = self.trainer.take().unwrap();
        let training_result = tokio::task::spawn_blocking(move || {
            trainer.train(all_samples.clone(), all_samples)
        }).await;

        self.is_training = false;

        match training_result {
            Ok(losses) => {
                let final_loss = losses.last().copied().unwrap_or(0.0);
                // Put trainer back
                let new_trainer = tokio::task::spawn_blocking(move || {
                    use burn_ndarray::NdArray;
                    let device = NdArray::default();
                    let config = TrainingConfig {
                        learning_rate: 0.001,
                        num_epochs: 10,
                        batch_size: 4,
                        weight_decay: 0.0001,
                        num_workers: 1,
                    };
                    GnnTrainer::new(config, device)
                }).await.map_err(|e| format!("Failed to recreate trainer: {:?}", e))?;

                self.trainer = Some(new_trainer);
                Ok(final_loss)
            }
            Err(e) => {
                // Recreate trainer on error
                let new_trainer = tokio::task::spawn_blocking(move || {
                    use burn_ndarray::NdArray;
                    let device = NdArray::default();
                    let config = TrainingConfig {
                        learning_rate: 0.001,
                        num_epochs: 10,
                        batch_size: 4,
                        weight_decay: 0.0001,
                        num_workers: 1,
                    };
                    GnnTrainer::new(config, device)
                }).await.map_err(|e| format!("Failed to recreate trainer: {:?}", e))?;

                self.trainer = Some(new_trainer);
                Err(format!("Training failed: {:?}", e))
            }
        }
    }

    async fn predict(&self, pih: &ProgramInteractionHypergraph) -> Result<f32, String> {
        if let Some(trainer) = &self.trainer {
            let pih_clone = pih.clone();
            let result = tokio::task::spawn_blocking(move || {
                trainer.predict_phi_improvement(&pih_clone)
            }).await;

            match result {
                Ok(improvement) => Ok(improvement),
                Err(e) => Err(format!("Prediction failed: {:?}", e)),
            }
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
        let instances = self.actor_instances.read().await;

        if let Some(instance) = instances.get(&actor_id) {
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
        let stream = tokio::net::TcpStream::connect(addr).await
            .map_err(|e| format!("Failed to connect to GNN service: {}", e))?;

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
/// Note: This requires mutable access to send messages, so it's not directly implemented.
/// Instead, provide a wrapper that holds a mutable reference.
pub struct GnnLearningCapability<'a> {
    client: &'a mut GnnServiceClient,
    actor_id: String,
}

impl<'a> GnnLearningCapability<'a> {
    pub fn new(client: &'a mut GnnServiceClient, actor_id: &str) -> Self {
        Self {
            client,
            actor_id: actor_id.to_string(),
        }
    }
}

#[async_trait]
impl<'a> LearningCapability for GnnLearningCapability<'a> {
    async fn initialize_learning(&self) -> Result<(), String> {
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
    }

    fn predict_phi_improvement(&self) -> Option<f32> {
        // Synchronous prediction not available with external process
        // Would need to implement async version or cache predictions
        None
    }

    async fn learn_from_teacher(&self) -> Result<(), String> {
        // This is a simplified implementation
        // In a real system, this would get teacher data and send to GNN service
        Ok(())
    }
}

/// Starts the GNN service
pub async fn start_gnn_service() -> Result<mpsc::UnboundedReceiver<(GnnServiceMessage, mpsc::UnboundedSender<GnnServiceResponse>)>, String> {
    let (message_sender, message_receiver) = mpsc::unbounded_channel();
    let service = Arc::new(GnnService::new());

    tokio::spawn(async move {
        let mut receiver = message_receiver;

        while let Some((message, response_sender)) = receiver.recv().await {
            let service = Arc::clone(&service);
            let response = service.process_message(message).await;

            if let Err(_) = response_sender.send(response) {
                eprintln!("Failed to send response from GNN service");
            }
        }
    });

    Ok(message_receiver)
}
