//! `burn`-based GNN model for learning on Program Interaction Hypergraphs.
//!
//! This module defines the neural network architecture using the `burn` framework.
//! It includes the core GNN model, its configuration, and the forward pass logic
//! for processing graph data.

use burn::{
    config::Config,
    module::Module,
    nn::{self, Embedding, EmbeddingConfig, Linear, LinearConfig},
    tensor::{backend::Backend, Tensor, Int, Float, TensorData},
};

use crate::core::{NodeKind, ProgramInteractionHypergraph}; // Import PIH type

/// Configuration for the GNN model.
///
/// Defines the hyperparameters for the network architecture, such as embedding
/// dimensions, hidden layer sizes, and the number of node types.
#[derive(Config)]
pub struct GnnConfig {
    /// The dimension of the node embeddings.
    pub embedding_dim: usize,
    /// The number of unique node types from `NodeKind` enum.
    pub num_node_types: usize,
    /// The dimension of the hidden layers in the GNN.
    pub hidden_dim: usize,
    /// The dimension of the final output from the GNN for each node.
    pub output_dim: usize,
    /// Dropout probability for regularization.
    #[config(default = "0.1")]
    pub dropout: f64,
}

#[derive(Module, Debug)]
pub struct GraphConv<B: Backend> {
    linear: Linear<B>,
}

impl<B: Backend> GraphConv<B> {
    /// Creates a new graph convolution layer.
    pub fn new(input_dim: usize, output_dim: usize, device: &B::Device) -> Self {
        Self {
            linear: LinearConfig::new(input_dim, output_dim).init(device),
        }
    }

    /// Performs a forward pass through the graph convolution layer.
    /// This implements the core message passing logic: `A * X * W`.
    pub fn forward(&self, adj: Tensor<B, 2>, x: Tensor<B, 2>) -> Tensor<B, 2> {
        // A * X: Aggregate features from neighbors
        let aggregated = adj.matmul(x);
        // (A * X) * W: Apply linear transformation
        self.linear.forward(aggregated)
    }
}


/// The GNN model structure.
///
/// Contains the layers of the network, including the initial node embedding layer
/// and subsequent graph processing layers.
#[derive(Module, Debug)]
pub struct GnnModel<B: Backend> {
    /// Embedding layer for node types.
    node_embedding: Embedding<B>,
    /// First graph convolution layer.
    gconv1: GraphConv<B>,
    /// Second graph convolution layer.
    gconv2: GraphConv<B>,
    /// Dropout layer.
    dropout: nn::Dropout,
}

impl GnnConfig {
    /// The number of variants in the `NodeKind` enum.
    /// This should be kept in sync with the definition in `core.rs`.
    const NUM_NODE_TYPES: usize = 6; // Val, Obj, State, Ctrl, UI, Other

    /// Creates a new GNN configuration with default node type count.
    pub fn with_dims(embedding_dim: usize, hidden_dim: usize, output_dim: usize) -> Self {
        Self {
            embedding_dim,
            num_node_types: Self::NUM_NODE_TYPES,
            hidden_dim,
            output_dim,
            dropout: 0.1,
        }
    }

    /// Initializes a new `GnnModel` with this configuration.
    pub fn init<B: Backend>(&self, device: &B::Device) -> GnnModel<B> {
        GnnModel {
            node_embedding: EmbeddingConfig::new(self.num_node_types, self.embedding_dim).init(device),
            gconv1: GraphConv::new(self.embedding_dim, self.hidden_dim, device),
            gconv2: GraphConv::new(self.hidden_dim, self.output_dim, device),
            dropout: nn::DropoutConfig::new(self.dropout).init(),
        }
    }
}

impl<B: Backend> GnnModel<B> {
    /// The forward pass for the GNN model.
    ///
    /// This now performs actual message passing using the adjacency matrix.
    ///
    /// # Arguments
    ///
    /// * `node_types`: A tensor of integer IDs for each node's type. `[num_nodes]`
    /// * `adj_matrix`: The adjacency matrix of the graph. `[num_nodes, num_nodes]`
    ///
    /// # Returns
    ///
    /// * A tensor of output embeddings for each node. `[num_nodes, output_dim]`
    pub fn forward(&self, node_types: Tensor<B, 1, Int>, adj_matrix: Tensor<B, 2>) -> Tensor<B, 2> {
        let num_nodes = node_types.dims()[0];

        // 1. Reshape for embedding layer [num_nodes] -> [num_nodes, 1]
        let x = node_types.reshape([num_nodes, 1]);

        // 2. Convert node type IDs to dense vector embeddings.
        let x = self.node_embedding.forward(x); // Shape: [num_nodes, 1, embedding_dim]

        // 3. Squeeze the extra dimension to get [num_nodes, embedding_dim]
        let x = x.squeeze(1);

        // 4. Perform first round of message passing.
        let x = self.gconv1.forward(adj_matrix.clone(), x);
        let x = self.dropout.forward(x);
        let x = burn::tensor::activation::relu(x);

        // 5. Perform second round of message passing.
        let x = self.gconv2.forward(adj_matrix, x);

        x
    }
}

/// Convert a Program Interaction Hypergraph to tensors for GNN processing.
///
/// This function extracts node types and builds an adjacency matrix from the PIH structure.
pub fn convert_pih_to_tensors<B: Backend>(
    pih: &ProgramInteractionHypergraph,
    device: &B::Device,
) -> (Tensor<B, 1, Int>, Tensor<B, 2, Float>)
where
    B: Backend,
{
    let num_nodes = pih.nodes.len();

    // Convert node types to integer IDs
    let node_type_ids: Vec<i32> = pih.nodes
        .iter()
        .map(|node| node_kind_to_id(&node.kind))
        .collect();

    // Create node types tensor
    let node_types_data = TensorData::new(node_type_ids, [num_nodes]);
    let node_types = Tensor::<B, 1, Int>::from_data(node_types_data, device);

    // Build adjacency matrix (simple binary matrix for now)
    let mut adj_matrix = vec![vec![0.0f32; num_nodes]; num_nodes];

    // Populate adjacency matrix based on incidences
    for incidence in &pih.incidences {
        if let (Some(node_idx), Some(edge_idx)) = (
            pih.nodes.iter().position(|n| n.id == incidence.node),
            pih.edges.iter().position(|e| e.id == incidence.edge)
        ) {
            // Create connection between edge and node
            adj_matrix[node_idx][edge_idx] = 1.0;
            adj_matrix[edge_idx][node_idx] = 1.0; // Bidirectional for simplicity
        }
    }

    // Flatten the adjacency matrix for tensor creation
    let adj_flat: Vec<f32> = adj_matrix.into_iter().flatten().collect();
    let adj_data = TensorData::new(adj_flat, [num_nodes, num_nodes]);
    let adj_tensor = Tensor::<B, 2, Float>::from_data(adj_data, device);

    (node_types, adj_tensor)
}

/// Convert a NodeKind enum to an integer ID for embedding lookup.
fn node_kind_to_id(kind: &NodeKind) -> i32 {
    match kind {
        NodeKind::Val => 0,
        NodeKind::Obj => 1,
        NodeKind::State => 2,
        NodeKind::Ctrl => 3,
        NodeKind::UI => 4,
        NodeKind::Other => 5,
    }
}
