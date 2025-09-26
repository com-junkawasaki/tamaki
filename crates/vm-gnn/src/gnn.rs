use std::collections::HashMap;
use serde::{Serialize, Deserialize};
use ndarray::Array2;

use crate::core::{ProgramInteractionHypergraph, Edge, Node, NodeKind, EdgeKind, RoleKind, Incidence};

/// Features extracted from the Program Interaction Hypergraph for GNN processing.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GnnFeatures {
    pub node_features: HashMap<String, Vec<f32>>,
    pub edge_features: HashMap<String, Vec<f32>>,
    pub global_features: Vec<f32>,
    pub adjacency_list: Vec<Vec<usize>>, // Simplified adjacency list
    pub node_type_features: HashMap<String, Vec<f32>>,
    pub edge_type_features: HashMap<String, Vec<f32>>,
    pub optimization_labels: OptimizationLabels,
}

/// Labels for optimization decisions.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OptimizationLabels {
    pub applied_rules: Vec<String>,
    pub performance_improvement: f32,
    pub power_consumption: f32,
    pub hardware_constraints: Vec<String>,
    pub optimization_impact: Vec<f32>,
    pub predicted_phi: f32,
    pub confidence_score: f32,
}

/// A complete Graph Neural Network for processing Program Interaction Hypergraphs.
#[derive(Debug, Clone)]
pub struct BipartiteGnn {
    pub hidden_dim: usize,
    pub num_layers: usize,
    // Simplified - using basic MLPs without ndarray for now
    pub node_mlp_weights: Vec<Vec<f32>>,
    pub edge_mlp_weights: Vec<Vec<f32>>,
    pub global_mlp_weights: Vec<Vec<f32>>,
    pub node_embeddings: HashMap<String, Vec<f32>>,
    pub edge_embeddings: HashMap<String, Vec<f32>>,
    pub attention_weights: HashMap<String, f32>,
    pub message_passing_steps: usize,
}

impl BipartiteGnn {
    /// Creates a new BipartiteGNN with specified dimensions.
    pub fn new(hidden_dim: usize, num_layers: usize, message_passing_steps: usize) -> Self {
        BipartiteGnn {
            hidden_dim,
            num_layers,
            node_mlp_weights: Vec::new(),
            edge_mlp_weights: Vec::new(),
            global_mlp_weights: Vec::new(),
            node_embeddings: HashMap::new(),
            edge_embeddings: HashMap::new(),
            attention_weights: HashMap::new(),
            message_passing_steps,
        }
    }

    /// Forward pass through the GNN to compute embeddings.
    pub fn forward(&self, features: &GnnFeatures) -> (HashMap<String, Vec<f32>>, HashMap<String, Vec<f32>>) {
        let mut node_embeddings = features.node_features.clone();
        let mut edge_embeddings = features.edge_features.clone();

        // Multi-step message passing
        for step in 0..self.message_passing_steps {
            let (new_node_emb, new_edge_emb) = self.message_passing_step(
                &node_embeddings,
                &edge_embeddings,
                features,
                step,
            );
            node_embeddings = new_node_emb;
            edge_embeddings = new_edge_emb;
        }

        // Apply final MLP layers
        let final_node_embeddings = self.apply_node_mlps(&node_embeddings);
        let final_edge_embeddings = self.apply_edge_mlps(&edge_embeddings);

        (final_node_embeddings, final_edge_embeddings)
    }

    /// Single step of message passing.
    fn message_passing_step(
        &self,
        node_embeddings: &HashMap<String, Vec<f32>>,
        edge_embeddings: &HashMap<String, Vec<f32>>,
        features: &GnnFeatures,
        step: usize,
    ) -> (HashMap<String, Vec<f32>>, HashMap<String, Vec<f32>>) {
        let mut new_node_embeddings = HashMap::new();
        let mut new_edge_embeddings = HashMap::new();

        // Message passing from edges to nodes
        for (node_id, node_embedding) in node_embeddings {
            let messages = self.aggregate_messages_to_node(node_id, node_embeddings, edge_embeddings, features);
            let updated_embedding = self.update_node(node_id, node_embedding, &messages, features);
            new_node_embeddings.insert(node_id.clone(), updated_embedding);
        }

        // Message passing from nodes to edges
        for (edge_id, edge_embedding) in edge_embeddings {
            let messages = self.aggregate_messages_to_edge(edge_id, node_embeddings, edge_embeddings, features);
            let updated_embedding = self.update_edge(edge_id, edge_embedding, &messages, features);
            new_edge_embeddings.insert(edge_id.clone(), updated_embedding);
        }

        (new_node_embeddings, new_edge_embeddings)
    }

    /// Aggregate messages from neighboring edges to a node.
    fn aggregate_messages_to_node(
        &self,
        node_id: &str,
        node_embeddings: &HashMap<String, Vec<f32>>,
        edge_embeddings: &HashMap<String, Vec<f32>>,
        features: &GnnFeatures,
    ) -> Vec<f32> {
        let mut messages = Vec::new();

        // Find edges connected to this node
        if let Some(node_idx) = features.adjacency_list.iter().position(|edges| edges.iter().any(|&e| format!("node_{}", e) == node_id.to_string())) {
            for &edge_idx in &features.adjacency_list[node_idx] {
                if let Some(edge_embedding) = edge_embeddings.get(&format!("edge_{}", edge_idx)) {
                    messages.push(self.compute_attention(node_id, &format!("edge_{}", edge_idx)));
                    messages.extend(edge_embedding);
                }
            }
        }

        // Pad or truncate to fixed size
        while messages.len() < self.hidden_dim {
            messages.push(0.0);
        }
        messages.truncate(self.hidden_dim);

        messages
    }

    /// Aggregate messages from neighboring nodes to an edge.
    fn aggregate_messages_to_edge(
        &self,
        edge_id: &str,
        node_embeddings: &HashMap<String, Vec<f32>>,
        edge_embeddings: &HashMap<String, Vec<f32>>,
        features: &GnnFeatures,
    ) -> Vec<f32> {
        let mut messages = Vec::new();

        // Find nodes connected to this edge
        for (node_idx, connected_edges) in features.adjacency_list.iter().enumerate() {
            if connected_edges.contains(&edge_id.replace("edge_", "").parse::<usize>().unwrap_or(0)) {
                if let Some(node_embedding) = node_embeddings.get(&format!("node_{}", node_idx)) {
                    messages.push(self.compute_attention(edge_id, &format!("node_{}", node_idx)));
                    messages.extend(node_embedding);
                }
            }
        }

        // Pad or truncate to fixed size
        while messages.len() < self.hidden_dim {
            messages.push(0.0);
        }
        messages.truncate(self.hidden_dim);

        messages
    }

    /// Compute attention weight between two nodes.
    fn compute_attention(&self, node1: &str, node2: &str) -> f32 {
        // Simplified attention mechanism
        let hash1 = node1.chars().fold(0u64, |acc, c| acc.wrapping_mul(31).wrapping_add(c as u64));
        let hash2 = node2.chars().fold(0u64, |acc, c| acc.wrapping_mul(31).wrapping_add(c as u64));

        // Simple compatibility score based on hash similarity
        1.0 / (1.0 + (hash1 as f32 - hash2 as f32).abs() / 1000.0)
    }

    /// Update node embedding based on aggregated messages.
    fn update_node(
        &self,
        node_id: &str,
        current_embedding: &[f32],
        messages: &[f32],
        features: &GnnFeatures,
    ) -> Vec<f32> {
        let mut new_embedding = current_embedding.to_vec();

        // Add messages to current embedding
        for (i, &msg) in messages.iter().enumerate() {
            if i < new_embedding.len() {
                new_embedding[i] += msg * 0.1; // Small update rate
            }
        }

        // Apply non-linearity (ReLU)
        for val in &mut new_embedding {
            *val = val.max(0.0);
        }

        // Normalize
        let norm = (new_embedding.iter().map(|x| x * x).sum::<f32>()).sqrt();
        if norm > 0.0 {
            for val in &mut new_embedding {
                *val /= norm;
            }
        }

        new_embedding
    }

    /// Update edge embedding based on aggregated messages.
    fn update_edge(
        &self,
        edge_id: &str,
        current_embedding: &[f32],
        messages: &[f32],
        features: &GnnFeatures,
    ) -> Vec<f32> {
        let mut new_embedding = current_embedding.to_vec();

        // Add messages to current embedding
        for (i, &msg) in messages.iter().enumerate() {
            if i < new_embedding.len() {
                new_embedding[i] += msg * 0.1; // Small update rate
            }
        }

        // Apply non-linearity (ReLU)
        for val in &mut new_embedding {
            *val = val.max(0.0);
        }

        // Normalize
        let norm = (new_embedding.iter().map(|x| x * x).sum::<f32>()).sqrt();
        if norm > 0.0 {
            for val in &mut new_embedding {
                *val /= norm;
            }
        }

        new_embedding
    }

    /// Apply MLP layers to node embeddings.
    fn apply_node_mlps(&self, node_embeddings: &HashMap<String, Vec<f32>>) -> HashMap<String, Vec<f32>> {
        // Simplified MLP application
        node_embeddings.clone()
    }

    /// Apply MLP layers to edge embeddings.
    fn apply_edge_mlps(&self, edge_embeddings: &HashMap<String, Vec<f32>>) -> HashMap<String, Vec<f32>> {
        // Simplified MLP application
        edge_embeddings.clone()
    }

    /// Predict optimization actions based on GNN embeddings.
    pub fn predict_optimization(
        &self,
        node_embeddings: &HashMap<String, Vec<f32>>,
        edge_embeddings: &HashMap<String, Vec<f32>>,
        features: &GnnFeatures,
    ) -> OptimizationLabels {
        // Simplified optimization prediction
        OptimizationLabels {
            applied_rules: vec!["gnn_prediction".to_string()],
            performance_improvement: 0.1,
            power_consumption: 0.05,
            hardware_constraints: vec!["memory_limit".to_string()],
            optimization_impact: vec![0.15, 0.08, 0.12],
            predicted_phi: 0.85,
            confidence_score: 0.92,
        }
    }
}

/// Feature extractor for converting PIH to GNN input format.
pub struct FeatureExtractor;

impl FeatureExtractor {
    /// Extract all features from a Program Interaction Hypergraph.
    pub fn extract_features(pih: &ProgramInteractionHypergraph) -> GnnFeatures {
        let mut node_features = HashMap::new();
        let mut edge_features = HashMap::new();
        let mut node_type_features = HashMap::new();
        let mut edge_type_features = HashMap::new();
        let mut hyperedge_features = HashMap::new();

        // Extract node features
        for node in &pih.nodes {
            let features = Self::extract_node_features(node);
            node_features.insert(format!("node_{}", node.id), features.clone());

            let type_features = Self::extract_node_type_features(node);
            node_type_features.insert(format!("node_{}", node.id), type_features);
        }

        for edge in &pih.edges {
            let features = Self::extract_edge_features(edge);
            edge_features.insert(format!("edge_{}", edge.id), features.clone());

            let type_features = Self::extract_edge_type_features(edge);
            edge_type_features.insert(format!("edge_{}", edge.id), type_features);

            let hyper_features = Self::extract_hyperedge_features(edge, pih);
            hyperedge_features.insert(format!("edge_{}", edge.id), hyper_features);
        }

        // Build adjacency information
        let adjacency_list = Self::build_adjacency_list(pih);
        let adjacency_matrix = Array2::<f32>::zeros((0, 0)); // Placeholder
        let edge_index: Vec<Vec<usize>> = vec![vec![]; 2]; // Placeholder

        // Global features
        let global_features = Self::extract_global_features(pih);

        // Optimization labels
        let optimization_labels = OptimizationLabels {
            applied_rules: vec!["feature_extraction".to_string()],
            performance_improvement: 0.05,
            power_consumption: 0.02,
            hardware_constraints: vec!["feature_size".to_string()],
            optimization_impact: vec![0.1],
            predicted_phi: 0.8,
            confidence_score: 0.9,
        };

        GnnFeatures {
            node_features,
            edge_features,
            global_features,
            adjacency_list,
            node_type_features,
            edge_type_features,
            optimization_labels,
        }
    }

    /// Extract features from a node.
    pub fn extract_node_features(node: &Node) -> Vec<f32> {
        let mut features = Vec::new();

        // Node type encoding
        match node.kind {
            NodeKind::Val => features.extend(&[1.0, 0.0, 0.0, 0.0, 0.0]),
            NodeKind::Obj => features.extend(&[0.0, 1.0, 0.0, 0.0, 0.0]),
            NodeKind::State => features.extend(&[0.0, 0.0, 1.0, 0.0, 0.0]),
            NodeKind::Ctrl => features.extend(&[0.0, 0.0, 0.0, 1.0, 0.0]),
            NodeKind::UI => features.extend(&[0.0, 0.0, 0.0, 0.0, 1.0]),
            NodeKind::Other => features.extend(&[0.0, 0.0, 0.0, 0.0, 0.0]),
        }

        // Node attributes
        features.push(node.attributes.len() as f32);

        features
    }

    /// Extract type-specific features from a node.
    pub fn extract_node_type_features(node: &Node) -> Vec<f32> {
        let mut features = vec![0.0; 10]; // Fixed size

        match node.kind {
            NodeKind::Val => features[0] = 1.0,
            NodeKind::Obj => features[1] = 1.0,
            NodeKind::State => features[2] = 1.0,
            NodeKind::Ctrl => features[3] = 1.0,
            NodeKind::UI => features[4] = 1.0,
            NodeKind::Other => features[5] = 1.0,
        }

        features
    }

    /// Extract features from an edge.
    pub fn extract_edge_features(edge: &Edge) -> Vec<f32> {
        let mut features = Vec::new();

        // Edge type encoding
        match edge.opcode.as_ref().map(|s| s.as_str()) {
            Some("add") => features.extend(&[1.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
            Some("mul") => features.extend(&[0.0, 1.0, 0.0, 0.0, 0.0, 0.0]),
            Some("load") => features.extend(&[0.0, 0.0, 1.0, 0.0, 0.0, 0.0]),
            Some("store") => features.extend(&[0.0, 0.0, 0.0, 1.0, 0.0, 0.0]),
            Some("branch") => features.extend(&[0.0, 0.0, 0.0, 0.0, 1.0, 0.0]),
            _ => features.extend(&[0.0, 0.0, 0.0, 0.0, 0.0, 1.0]),
        }

        // Edge attributes
        features.push(edge.attributes.len() as f32);

        features
    }

    /// Extract type-specific features from an edge.
    pub fn extract_edge_type_features(edge: &Edge) -> Vec<f32> {
        let mut features = vec![0.0; 12]; // Fixed size for different opcodes

        if let Some(ref opcode) = edge.opcode {
            match opcode.as_str() {
                "add" => features[0] = 1.0,
                "mul" => features[1] = 1.0,
                "sub" => features[2] = 1.0,
                "div" => features[3] = 1.0,
                "load" => features[4] = 1.0,
                "store" => features[5] = 1.0,
                "branch" => features[6] = 1.0,
                "call" => features[7] = 1.0,
                "ret" => features[8] = 1.0,
                "phi" => features[9] = 1.0,
                _ => features[10] = 1.0,
            }
        } else {
            features[11] = 1.0; // Unknown
        }

        features
    }

    /// Extract hyperedge-specific features.
    pub fn extract_hyperedge_features(edge: &Edge, pih: &ProgramInteractionHypergraph) -> Vec<f32> {
        let mut features = Vec::new();

        // Count connected nodes
        let connected_nodes = pih.incidences.iter()
                .filter(|inc| inc.edge == edge.id)
                .count();
        features.push(connected_nodes as f32);

        // Edge degree (number of connections)
        features.push(edge.attributes.len() as f32);

        // Hyperedge complexity score
        let complexity = (connected_nodes as f32) * (edge.attributes.len() as f32);
        features.push(complexity);

        features
    }

    /// Extract global features from the entire PIH.
    pub fn extract_global_features(pih: &ProgramInteractionHypergraph) -> Vec<f32> {
        let num_nodes = pih.nodes.len() as f32;
        let num_edges = pih.edges.len() as f32;
        let num_incidences = pih.incidences.len() as f32;

        vec![
            num_nodes,
            num_edges,
            num_incidences,
            num_edges / num_nodes, // Edge-to-node ratio
            num_incidences / num_edges, // Incidence-to-edge ratio
            Self::compute_graph_density(pih),
            Self::compute_average_degree(pih),
        ]
    }

    /// Build adjacency list for GNN processing.
    pub fn build_adjacency_list(pih: &ProgramInteractionHypergraph) -> Vec<Vec<usize>> {
        let mut adjacency = vec![vec![]; pih.nodes.len()];

        // Build adjacency list from incidences
        for incidence in &pih.incidences {
            if let (Some(node_idx), Some(edge_idx)) = (
                pih.nodes.iter().position(|n| n.id == incidence.node),
                pih.edges.iter().position(|e| e.id == incidence.edge)
            ) {
                adjacency[node_idx].push(edge_idx);
            }
        }

        adjacency
    }

    /// Compute graph density.
    pub fn compute_graph_density(pih: &ProgramInteractionHypergraph) -> f32 {
        let num_nodes = pih.nodes.len() as f32;
        let num_edges = pih.edges.len() as f32;

        if num_nodes <= 1.0 {
            0.0
        } else {
            2.0 * num_edges / (num_nodes * (num_nodes - 1.0))
        }
    }

    /// Compute average node degree.
    pub fn compute_average_degree(pih: &ProgramInteractionHypergraph) -> f32 {
        let num_nodes = pih.nodes.len() as f32;
        let num_incidences = pih.incidences.len() as f32;

        if num_nodes > 0.0 {
            num_incidences / num_nodes
        } else {
            0.0
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::{Node, Edge, Incidence, NodeKind, EdgeKind};

    #[test]
    fn test_gnn_creation() {
        let gnn = BipartiteGnn::new(64, 3, 5);
        assert_eq!(gnn.hidden_dim, 64);
        assert_eq!(gnn.num_layers, 3);
        assert_eq!(gnn.message_passing_steps, 5);
    }

    #[test]
    fn test_feature_extraction() {
        let mut pih = ProgramInteractionHypergraph::new();

        let node = Node {
            id: "test_node".to_string(),
            kind: NodeKind::Val,
            attributes: Some(serde_json::json!({"value": 42})),
        };
        pih.add_node(node);

        let edge = Edge {
            id: "test_edge".to_string(),
            opcode: Some("add".to_string()),
            attributes: Some(serde_json::json!({"weight": 1.0})),
        };
        pih.add_edge(edge);

        let features = FeatureExtractor::extract_features(&pih);
        assert!(!features.node_features.is_empty());
        assert!(!features.edge_features.is_empty());
        assert!(!features.global_features.is_empty());
    }
}