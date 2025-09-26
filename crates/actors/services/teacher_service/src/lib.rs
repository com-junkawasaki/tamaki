//! # Teacher Service
//!
//! This service provides teacher capabilities for generating training data.
//! Following SOLID principles, it handles all teacher operations externally to actors.
//!
//! ## Architecture
//! - Runs as separate service
//! - Provides teacher data generation
//! - Isolates API calls and complex analysis from actor logic

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::RwLock;
use vm_types::{ProgramInteractionHypergraph, ActorId};
use vm_gnn::{OpenRouterTeacher, TeacherData};
use actors_interfaces::*;

/// Teacher service configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TeacherServiceConfig {
    pub api_key: String,
    pub model: String,
    pub temperature: f64,
    pub max_tokens: usize,
}

impl Default for TeacherServiceConfig {
    fn default() -> Self {
        Self {
            api_key: "".to_string(),
            model: "anthropic/claude-3.5-sonnet".to_string(),
            temperature: 0.1,
            max_tokens: 4096,
        }
    }
}

/// Messages for teacher service communication
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TeacherServiceMessage {
    /// Analyze PIH and generate teacher data
    Analyze { actor_id: ActorId, pih: ProgramInteractionHypergraph },
    /// Get teacher status
    GetStatus { actor_id: ActorId },
    /// Update teacher configuration
    UpdateConfig { actor_id: ActorId, config: TeacherServiceConfig },
}

/// Response messages from teacher service
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TeacherServiceResponse {
    /// Analysis result
    Analyzed { actor_id: ActorId, teacher_data: Option<TeacherData>, error: Option<String> },
    /// Status information
    Status { actor_id: ActorId, is_initialized: bool, last_analysis: Option<u128> },
    /// Configuration update result
    ConfigUpdated { actor_id: ActorId, success: bool, error: Option<String> },
}

/// Teacher service instance for a specific actor
struct ActorTeacherInstance {
    teacher: Option<OpenRouterTeacher>,
    config: TeacherServiceConfig,
    last_analysis: Option<u128>,
}

impl ActorTeacherInstance {
    fn new() -> Self {
        Self {
            teacher: None,
            config: TeacherServiceConfig::default(),
            last_analysis: None,
        }
    }

    async fn initialize(&mut self, config: TeacherServiceConfig) -> Result<(), String> {
        self.config = config.clone();
        self.teacher = Some(OpenRouterTeacher::new(config.api_key.clone()));
        Ok(())
    }

    async fn analyze(&mut self, pih: &ProgramInteractionHypergraph) -> Result<TeacherData, String> {
        if let Some(teacher) = &self.teacher {
            let teacher_data = teacher.analyze_pih(pih).await?;
            self.last_analysis = Some(std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos());
            Ok(teacher_data)
        } else {
            Err("Teacher not initialized".to_string())
        }
    }
}

/// Main teacher service
pub struct TeacherService {
    actor_instances: Arc<RwLock<std::collections::HashMap<ActorId, ActorTeacherInstance>>>,
}

impl TeacherService {
    /// Creates a new teacher service
    pub fn new() -> Self {
        Self {
            actor_instances: Arc::new(RwLock::new(std::collections::HashMap::new())),
        }
    }

    /// Processes a teacher service message
    pub async fn process_message(&self, message: TeacherServiceMessage) -> TeacherServiceResponse {
        match message {
            TeacherServiceMessage::Analyze { actor_id, pih } => {
                self.analyze_for_actor(actor_id, pih).await
            }
            TeacherServiceMessage::GetStatus { actor_id } => {
                self.get_actor_status(actor_id).await
            }
            TeacherServiceMessage::UpdateConfig { actor_id, config } => {
                self.update_actor_config(actor_id, config).await
            }
        }
    }

    async fn analyze_for_actor(&self, actor_id: ActorId, pih: ProgramInteractionHypergraph) -> TeacherServiceResponse {
        let instances = self.actor_instances.read().await;

        if let Some(instance) = instances.get(&actor_id) {
            // Drop the read lock before analysis
            drop(instances);

            // Perform analysis with write access
            let mut instances = self.actor_instances.write().await;
            if let Some(instance) = instances.get_mut(&actor_id) {
                let result = instance.analyze(&pih).await;

                match result {
                    Ok(teacher_data) => TeacherServiceResponse::Analyzed {
                        actor_id,
                        teacher_data: Some(teacher_data),
                        error: None,
                    },
                    Err(e) => TeacherServiceResponse::Analyzed {
                        actor_id,
                        teacher_data: None,
                        error: Some(e),
                    },
                }
            } else {
                TeacherServiceResponse::Analyzed {
                    actor_id,
                    teacher_data: None,
                    error: Some("Actor instance lost during analysis".to_string()),
                }
            }
        } else {
            TeacherServiceResponse::Analyzed {
                actor_id,
                teacher_data: None,
                error: Some("Actor not initialized".to_string()),
            }
        }
    }

    async fn get_actor_status(&self, actor_id: ActorId) -> TeacherServiceResponse {
        let instances = self.actor_instances.read().await;

        let (is_initialized, last_analysis) = if let Some(instance) = instances.get(&actor_id) {
            (instance.teacher.is_some(), instance.last_analysis)
        } else {
            (false, None)
        };

        TeacherServiceResponse::Status {
            actor_id,
            is_initialized,
            last_analysis,
        }
    }

    async fn update_actor_config(&self, actor_id: ActorId, config: TeacherServiceConfig) -> TeacherServiceResponse {
        let mut instances = self.actor_instances.write().await;

        let instance = instances.entry(actor_id.clone()).or_insert_with(ActorTeacherInstance::new);

        let result = instance.initialize(config).await;

        match result {
            Ok(_) => TeacherServiceResponse::ConfigUpdated {
                actor_id,
                success: true,
                error: None,
            },
            Err(e) => TeacherServiceResponse::ConfigUpdated {
                actor_id,
                success: false,
                error: Some(e),
            },
        }
    }
}

/// Teacher service client for actors
pub struct TeacherServiceClient {
    sender: tokio::sync::mpsc::UnboundedSender<(TeacherServiceMessage, tokio::sync::mpsc::UnboundedSender<TeacherServiceResponse>)>,
}

impl TeacherServiceClient {
    /// Creates a new client connected to a teacher service
    pub fn new(sender: tokio::sync::mpsc::UnboundedSender<(TeacherServiceMessage, tokio::sync::mpsc::UnboundedSender<TeacherServiceResponse>)>) -> Self {
        Self { sender }
    }

    /// Analyzes a PIH using the teacher service
    pub async fn analyze_pih(&self, actor_id: &ActorId, pih: &ProgramInteractionHypergraph) -> Result<TeacherData, String> {
        let (response_sender, mut response_receiver) = tokio::sync::mpsc::unbounded_channel();

        let message = TeacherServiceMessage::Analyze {
            actor_id: actor_id.clone(),
            pih: pih.clone(),
        };

        self.sender.send((message, response_sender))
            .map_err(|_| "Failed to send message to teacher service".to_string())?;

        let response = response_receiver.recv().await
            .ok_or("No response received from teacher service".to_string())?;

        match response {
            TeacherServiceResponse::Analyzed { teacher_data, error, .. } => {
                teacher_data.ok_or(error.unwrap_or("Unknown error".to_string()))
            }
            _ => Err("Unexpected response type".to_string()),
        }
    }

    /// Gets teacher service status
    pub async fn get_status(&self, actor_id: &ActorId) -> Result<(bool, Option<u128>), String> {
        let (response_sender, mut response_receiver) = tokio::sync::mpsc::unbounded_channel();

        let message = TeacherServiceMessage::GetStatus {
            actor_id: actor_id.clone(),
        };

        self.sender.send((message, response_sender))
            .map_err(|_| "Failed to send message to teacher service".to_string())?;

        let response = response_receiver.recv().await
            .ok_or("No response received from teacher service".to_string())?;

        match response {
            TeacherServiceResponse::Status { is_initialized, last_analysis, .. } => {
                Ok((is_initialized, last_analysis))
            }
            _ => Err("Unexpected response type".to_string()),
        }
    }
}

/// Learning capability implementation using teacher service
pub struct TeacherServiceLearningCapability {
    teacher_client: TeacherServiceClient,
}

impl TeacherServiceLearningCapability {
    pub fn new(teacher_client: TeacherServiceClient) -> Self {
        Self { teacher_client }
    }
}

#[async_trait]
impl LearningCapability for TeacherServiceLearningCapability {
    async fn initialize_learning(&self) -> Result<(), String> {
        // Teacher service handles initialization separately
        Ok(())
    }

    fn predict_phi_improvement(&self) -> Option<f32> {
        // This would require cached predictions or separate prediction service
        Some(0.05) // Placeholder
    }

    async fn learn_from_teacher(&self) -> Result<(), String> {
        // Learning is handled by GNN service, teacher provides data
        Ok(())
    }
}

/// Starts the teacher service
pub async fn start_teacher_service() -> Result<tokio::sync::mpsc::UnboundedReceiver<(TeacherServiceMessage, tokio::sync::mpsc::UnboundedSender<TeacherServiceResponse>)>, String> {
    let (message_sender, message_receiver) = tokio::sync::mpsc::unbounded_channel();
    let service = Arc::new(TeacherService::new());

    tokio::spawn(async move {
        let mut receiver = message_receiver;

        while let Some((message, response_sender)) = receiver.recv().await {
            let service = Arc::clone(&service);
            let response = service.process_message(message).await;

            if let Err(_) = response_sender.send(response) {
                eprintln!("Failed to send response from teacher service");
            }
        }
    });

    Ok(message_receiver)
}
