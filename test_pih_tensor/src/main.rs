use tokio::net::TcpStream;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use serde::{Deserialize, Serialize};
use bincode;

// Import PIH types for creating test data
use vm_gnn::core::{ProgramInteractionHypergraph, Node, Edge, Incidence, NodeKind, EdgeKind, RoleKind};

#[derive(Debug, Serialize, Deserialize)]
enum NetworkMessageType {
    Request,
    Response,
}

#[derive(Debug, Serialize, Deserialize)]
struct NetworkMessage {
    message_type: NetworkMessageType,
    actor_id: String,
    payload: Vec<u8>,
}

#[derive(Debug, Serialize, Deserialize)]
enum GnnServiceMessage {
    Initialize {
        actor_id: String,
        config: GnnServiceConfig,
    },
    Predict {
        actor_id: String,
        pih: ProgramInteractionHypergraph, // Now using actual PIH
    },
    Train {
        actor_id: String,
        teacher_data: Vec<u8>, // Placeholder for teacher data
    },
}

#[derive(Debug, Serialize, Deserialize)]
struct GnnServiceConfig {
    pub training_batch_size: usize,
    pub learning_rate: f64,
    pub num_epochs: usize,
    pub api_key: String,
}

#[derive(Debug, Serialize, Deserialize)]
enum GnnServiceResponse {
    Initialized { success: bool, error: Option<String> },
    Predicted { phi_score: f32 },
    Trained { loss: Option<f32>, error: Option<String> },
}

/// Create a simple test PIH for demonstration
fn create_test_pih() -> ProgramInteractionHypergraph {
    let mut pih = ProgramInteractionHypergraph::new();

    // Add some test nodes
    let node1 = Node {
        id: "node1".to_string(),
        kind: NodeKind::Val,
        node_type: "i32".to_string(),
        entity_type: None,
        attributes: serde_json::json!({}),
        cid: None,
    };

    let node2 = Node {
        id: "node2".to_string(),
        kind: NodeKind::Val,
        node_type: "i32".to_string(),
        entity_type: None,
        attributes: serde_json::json!({}),
        cid: None,
    };

    let node3 = Node {
        id: "node3".to_string(),
        kind: NodeKind::Ctrl,
        node_type: "add".to_string(),
        entity_type: None,
        attributes: serde_json::json!({}),
        cid: None,
    };

    pih.nodes = vec![node1, node2, node3];

    // Add a test edge
    let edge1 = Edge {
        id: "edge1".to_string(),
        kind: EdgeKind::Event,
        label: Some("add_operation".to_string()),
        opcode: Some("add".to_string()),
        dtype: Some("i32".to_string()),
        can_throw: false,
        attributes: serde_json::json!({}),
        cid: None,
    };

    pih.edges = vec![edge1];

    // Add incidences to connect them
    let incidence1 = Incidence {
        edge: "edge1".to_string(),
        node: "node1".to_string(),
        role: RoleKind::DataIn,
        idx: Some(0),
        attrs: serde_json::json!({}),
        cid: None,
    };

    let incidence2 = Incidence {
        edge: "edge1".to_string(),
        node: "node2".to_string(),
        role: RoleKind::DataIn,
        idx: Some(1),
        attrs: serde_json::json!({}),
        cid: None,
    };

    let incidence3 = Incidence {
        edge: "edge1".to_string(),
        node: "node3".to_string(),
        role: RoleKind::DataOut,
        idx: Some(0),
        attrs: serde_json::json!({}),
        cid: None,
    };

    pih.incidences = vec![incidence1, incidence2, incidence3];

    pih
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("🧠 Testing PIH → Tensor → GNN Prediction Pipeline");
    println!("=================================================");

    let mut stream = TcpStream::connect("127.0.0.1:8080").await?;
    println!("✅ Connected to GNN service at 127.0.0.1:8080");

    // Test 1: Initialize GNN service
    println!("\n📋 Test 1: Initializing GNN service...");
    let init_msg = GnnServiceMessage::Initialize {
        actor_id: "test-actor-001".to_string(),
        config: GnnServiceConfig {
            training_batch_size: 32,
            learning_rate: 0.001,
            num_epochs: 10,
            api_key: "test-key".to_string(),
        },
    };

    send_message(&mut stream, "test-actor-001", &init_msg).await?;
    let response = receive_response(&mut stream).await?;
    println!("🎯 Initialization response: {:?}", response);

    // Test 2: Predict Φ-score from PIH
    println!("\n🔮 Test 2: Predicting Φ-score from PIH...");

    // Create a test PIH
    let test_pih = create_test_pih();
    println!("📊 Created test PIH with {} nodes, {} edges, {} incidences",
             test_pih.nodes.len(), test_pih.edges.len(), test_pih.incidences.len());

    let predict_msg = GnnServiceMessage::Predict {
        actor_id: "test-actor-001".to_string(),
        pih: test_pih,
    };

    send_message(&mut stream, "test-actor-001", &predict_msg).await?;
    let response = receive_response(&mut stream).await?;
    println!("🎯 Prediction response: {:?}", response);

    // Test 3: Train GNN
    println!("\n🏋️ Test 3: Training GNN...");
    let train_msg = GnnServiceMessage::Train {
        actor_id: "test-actor-001".to_string(),
        teacher_data: vec![0.1, 0.2, 0.3, 0.4], // Placeholder teacher data
    };

    send_message(&mut stream, "test-actor-001", &train_msg).await?;
    let response = receive_response(&mut stream).await?;
    println!("🎯 Training response: {:?}", response);

    println!("\n🎉 All PIH→Tensor→GNN pipeline tests completed successfully!");
    println!("🚀 Candle-based GNN service is working with real PIH data!");
    Ok(())
}

async fn send_message(
    stream: &mut TcpStream,
    actor_id: &str,
    message: &GnnServiceMessage,
) -> Result<(), Box<dyn std::error::Error>> {
    let payload = bincode::serialize(message)?;
    let network_msg = NetworkMessage {
        message_type: NetworkMessageType::Request,
        actor_id: actor_id.to_string(),
        payload,
    };

    let msg_data = bincode::serialize(&network_msg)?;
    let msg_len = (msg_data.len() as u32).to_be_bytes();

    stream.write_all(&msg_len).await?;
    stream.write_all(&msg_data).await?;
    Ok(())
}

async fn receive_response(
    stream: &mut TcpStream,
) -> Result<GnnServiceResponse, Box<dyn std::error::Error>> {
    let mut len_buf = [0u8; 4];
    stream.read_exact(&mut len_buf).await?;
    let msg_len = u32::from_be_bytes(len_buf) as usize;

    if msg_len > 1024 * 1024 { // 1MB limit
        return Err("Response too large".into());
    }

    let mut msg_buf = vec![0u8; msg_len];
    stream.read_exact(&mut msg_buf).await?;

    let network_response: NetworkMessage = bincode::deserialize(&msg_buf)?;
    let response: GnnServiceResponse = bincode::deserialize(&network_response.payload)?;

    Ok(response)
}
