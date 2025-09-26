//! # OpenRouter Integration for Teacher Data Generation
//!
//! This module implements the pipeline for generating training data using OpenRouter API
//! as a teacher model (e.g., Claude 3.5 Sonnet, Grok). It analyzes Program Interaction
//! Hypergraphs (PIH) and generates Φ-score improvement suggestions and optimal code transformations.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use crate::core::{ProgramInteractionHypergraph, EdgeKind};
use crate::training::TrainingSample;
use vm_types::{CognitiveNodeKind};

/// OpenRouter API client configuration (replaces Gemini)
#[derive(Debug, Clone)]
pub struct OpenRouterConfig {
    pub api_key: String,
    pub model: String, // OpenRouter model identifier
    pub temperature: f64,
    pub max_tokens: usize,
}

/// OpenRouter API response structure (OpenAI-compatible)
#[derive(Debug, Deserialize)]
struct OpenRouterResponse {
    choices: Vec<OpenRouterChoice>,
}

#[derive(Debug, Deserialize)]
struct OpenRouterChoice {
    message: OpenRouterMessage,
}

#[derive(Debug, Deserialize)]
struct OpenRouterMessage {
    content: String,
}

/// Generated teacher data from Gemini analysis
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TeacherData {
    pub original_pih_summary: String,
    pub identified_issues: Vec<String>,
    pub suggested_improvements: Vec<String>,
    pub predicted_phi_improvement: f32,
    pub confidence_score: f32,
    pub generated_code_suggestions: HashMap<String, String>, // node_id -> improved_code
}

/// OpenRouter-powered teacher data generator
pub struct OpenRouterTeacher {
    config: OpenRouterConfig,
    client: reqwest::Client,
}

impl OpenRouterTeacher {
    /// Create a new OpenRouter teacher with API configuration
    pub fn new(api_key: String) -> Self {
        let config = OpenRouterConfig {
            api_key,
            model: "anthropic/claude-3.5-sonnet".to_string(), // Default to Claude 3.5 Sonnet
            temperature: 0.1, // Low temperature for consistent, high-quality suggestions
            max_tokens: 4096,
        };

        Self {
            config,
            client: reqwest::Client::new(),
        }
    }

    /// Analyze a PIH and generate teacher data for training
    pub async fn analyze_pih(&self, pih: &ProgramInteractionHypergraph) -> Result<TeacherData, String> {
        // Create analysis prompt
        let prompt = self.create_analysis_prompt(pih);

        // Call OpenRouter API
        let response_text = self.call_openrouter_api(&prompt).await?;

        // Parse response and create teacher data
        self.parse_openrouter_response(&response_text, pih)
    }

    /// Create analysis prompt for OpenRouter model
    fn create_analysis_prompt(&self, pih: &ProgramInteractionHypergraph) -> String {
        let mut prompt = String::new();

        prompt.push_str("# Program Interaction Hypergraph Analysis\n\n");
        prompt.push_str("You are an expert software architect analyzing a Program Interaction Hypergraph (PIH) ");
        prompt.push_str("that represents the internal structure of an autonomous software agent. ");
        prompt.push_str("Your task is to identify areas for improvement that would increase the agent's ");
        prompt.push_str("'Well-being' (Φ-score), which measures the quality of its self-organization and adaptation.\n\n");

        prompt.push_str("## PIH Structure Summary:\n");
        prompt.push_str(&self.summarize_pih(pih));

        prompt.push_str("\n## Analysis Requirements:\n");
        prompt.push_str("1. Identify performance bottlenecks, architectural issues, or suboptimal patterns\n");
        prompt.push_str("2. Suggest specific code improvements or structural changes\n");
        prompt.push_str("3. Estimate the Φ-score improvement (0.0 to 1.0 scale)\n");
        prompt.push_str("4. Provide confidence score for your analysis (0.0 to 1.0 scale)\n");
        prompt.push_str("5. Generate improved code snippets for key nodes\n\n");

        prompt.push_str("## Response Format (JSON):\n");
        prompt.push_str("```json\n");
        prompt.push_str("{\n");
        prompt.push_str("  \"issues\": [\"Issue 1 description\", \"Issue 2 description\"],\n");
        prompt.push_str("  \"improvements\": [\"Improvement 1 description\", \"Improvement 2 description\"],\n");
        prompt.push_str("  \"phi_improvement\": 0.25,\n");
        prompt.push_str("  \"confidence\": 0.85,\n");
        prompt.push_str("  \"code_suggestions\": {\n");
        prompt.push_str("    \"node_id_1\": \"improved code for node 1\",\n");
        prompt.push_str("    \"node_id_2\": \"improved code for node 2\"\n");
        prompt.push_str("  }\n");
        prompt.push_str("}\n");
        prompt.push_str("```\n");

        prompt
    }

    /// Summarize PIH structure for Gemini analysis
    fn summarize_pih(&self, pih: &ProgramInteractionHypergraph) -> String {
        let mut summary = String::new();

        summary.push_str(&format!("- Total nodes: {}\n", pih.nodes.len()));
        summary.push_str(&format!("- Total edges: {}\n", pih.edges.len()));
        summary.push_str(&format!("- Total incidences: {}\n", pih.incidences.len()));

        // Node type distribution
        let mut node_types = HashMap::new();
        for node in &pih.nodes {
            *node_types.entry(format!("{:?}", node.kind)).or_insert(0) += 1;
        }
        summary.push_str("\nNode types:\n");
        for (node_type, count) in node_types {
            summary.push_str(&format!("- {}: {}\n", node_type, count));
        }

        // Edge type distribution
        let mut edge_types = HashMap::new();
        for edge in &pih.edges {
            *edge_types.entry(format!("{:?}", edge.kind)).or_insert(0) += 1;
        }
        summary.push_str("\nEdge types:\n");
        for (edge_type, count) in edge_types {
            summary.push_str(&format!("- {}: {}\n", edge_type, count));
        }

        // Key nodes description
        summary.push_str("\nKey nodes:\n");
        for node in &pih.nodes {
            if matches!(node.kind, CognitiveNodeKind::Action | CognitiveNodeKind::Percept | CognitiveNodeKind::UI) {
                summary.push_str(&format!("- {} ({}): {}\n",
                    node.id, format!("{:?}", node.kind), node.node_type));
            }
        }

        summary
    }

    /// Call OpenRouter API with the analysis prompt
    async fn call_openrouter_api(&self, prompt: &str) -> Result<String, String> {
        let url = "https://openrouter.ai/api/v1/chat/completions";

        let request_body = serde_json::json!({
            "model": self.config.model,
            "messages": [{
                "role": "user",
                "content": prompt
            }],
            "temperature": self.config.temperature,
            "max_tokens": self.config.max_tokens,
            "top_p": 0.8
        });

        let response = self.client
            .post(url)
            .header("Authorization", format!("Bearer {}", self.config.api_key))
            .header("Content-Type", "application/json")
            .json(&request_body)
            .send()
            .await
            .map_err(|e| format!("API request failed: {}", e))?;

        if !response.status().is_success() {
            let status = response.status();
            let error_text = response.text().await.unwrap_or_default();
            return Err(format!("API request failed with status: {} - {}", status, error_text));
        }

        let response_text = response.text().await
            .map_err(|e| format!("Failed to read response: {}", e))?;

        // Parse OpenRouter response
        let openrouter_response: OpenRouterResponse = serde_json::from_str(&response_text)
            .map_err(|e| format!("Failed to parse OpenRouter response: {}", e))?;

        if openrouter_response.choices.is_empty() {
            return Err("No choices in OpenRouter response".to_string());
        }

        let generated_text = openrouter_response.choices[0]
            .message
            .content
            .clone();

        Ok(generated_text)
    }

    /// Parse OpenRouter response and create teacher data
    fn parse_openrouter_response(&self, response_text: &str, pih: &ProgramInteractionHypergraph) -> Result<TeacherData, String> {
        // Extract JSON from the response (it might be wrapped in markdown code blocks)
        let json_start = response_text.find('{');
        let json_end = response_text.rfind('}');

        if json_start.is_none() || json_end.is_none() {
            return Err("No JSON found in Gemini response".to_string());
        }

        let json_str = &response_text[json_start.unwrap()..=json_end.unwrap()];

        // Parse the JSON response
        #[derive(Deserialize)]
        struct GeminiAnalysis {
            issues: Vec<String>,
            improvements: Vec<String>,
            phi_improvement: f32,
            confidence: f32,
            code_suggestions: Option<HashMap<String, String>>,
        }

        let analysis: GeminiAnalysis = serde_json::from_str(json_str)
            .map_err(|e| format!("Failed to parse analysis JSON: {}", e))?;

        Ok(TeacherData {
            original_pih_summary: self.summarize_pih(pih),
            identified_issues: analysis.issues,
            suggested_improvements: analysis.improvements,
            predicted_phi_improvement: analysis.phi_improvement,
            confidence_score: analysis.confidence,
            generated_code_suggestions: analysis.code_suggestions.unwrap_or_default(),
        })
    }

    /// Generate training samples from teacher data
    pub fn generate_training_samples(&self, teacher_data: &TeacherData, original_pih: &ProgramInteractionHypergraph) -> Vec<TrainingSample> {
        // Create improved PIH based on teacher suggestions
        let improved_pih = self.apply_teacher_suggestions(original_pih, teacher_data);

        vec![
            TrainingSample {
                pih: original_pih.clone(),
                target_phi_improvement: 0.0, // Baseline: no improvement
                sample_weight: 1.0,
            },
            TrainingSample {
                pih: improved_pih,
                target_phi_improvement: teacher_data.predicted_phi_improvement,
                sample_weight: teacher_data.confidence_score, // Weight by confidence
            },
        ]
    }

    /// Apply teacher suggestions to create improved PIH
    fn apply_teacher_suggestions(&self, original_pih: &ProgramInteractionHypergraph, teacher_data: &TeacherData) -> ProgramInteractionHypergraph {
        let mut improved_pih = original_pih.clone();

        // Apply code suggestions to nodes
        for (node_id, improved_code) in &teacher_data.generated_code_suggestions {
            if let Some(node) = improved_pih.nodes.iter_mut().find(|n| n.id == *node_id) {
                // Update node attributes to reflect improvements
                let mut attributes = node.attributes.clone();
                attributes.insert("improved_code".to_string(), serde_json::json!(improved_code));
                attributes.insert("teacher_suggestion".to_string(), serde_json::json!(true));
                node.attributes = attributes;
            }
        }

        // Add metadata about the improvements
        let mut meta = improved_pih.meta.clone();
        meta.insert("teacher_analysis_applied".to_string(), serde_json::json!(true));
        meta.insert("predicted_phi_improvement".to_string(), serde_json::json!(teacher_data.predicted_phi_improvement));
        meta.insert("teacher_confidence".to_string(), serde_json::json!(teacher_data.confidence_score));
        improved_pih.meta = meta;

        improved_pih
    }

    /// Batch process multiple PIHs for training data generation
    pub async fn batch_generate_training_data(&self, pihs: Vec<ProgramInteractionHypergraph>) -> Result<Vec<TrainingSample>, String> {
        let mut all_samples = Vec::new();

        for pih in pihs {
            println!("Analyzing PIH with {} nodes...", pih.nodes.len());

            match self.analyze_pih(&pih).await {
                Ok(teacher_data) => {
                    println!("✓ Analysis complete. Predicted Φ improvement: {:.3}",
                           teacher_data.predicted_phi_improvement);
                    let samples = self.generate_training_samples(&teacher_data, &pih);
                    all_samples.extend(samples);
                }
                Err(e) => {
                    println!("✗ Analysis failed: {}", e);
                    // Still add the original PIH with zero improvement as baseline
                    all_samples.push(TrainingSample {
                        pih,
                        target_phi_improvement: 0.0,
                        sample_weight: 1.0,
                    });
                }
            }
        }

        Ok(all_samples)
    }
}

/// Utility function to create OpenRouter teacher instance
pub fn create_openrouter_teacher(api_key: String) -> OpenRouterTeacher {
    OpenRouterTeacher::new(api_key)
}

/// Mock implementation for testing without API calls
pub fn mock_teacher_analysis(pih: &ProgramInteractionHypergraph) -> TeacherData {
    TeacherData {
        original_pih_summary: format!("Mock analysis of PIH with {} nodes", pih.nodes.len()),
        identified_issues: vec![
            "Potential performance bottleneck in node interactions".to_string(),
            "Code structure could be more modular".to_string(),
        ],
        suggested_improvements: vec![
            "Optimize node connection patterns".to_string(),
            "Refactor code for better maintainability".to_string(),
        ],
        predicted_phi_improvement: 0.15,
        confidence_score: 0.8,
        generated_code_suggestions: HashMap::new(),
    }
}
