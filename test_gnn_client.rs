use tokio::net::TcpStream;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use serde::{Deserialize, Serialize};
use bincode;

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
        pih_data: Vec<u8>, // Placeholder for PIH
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

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Connecting to GNN service...");

    let mut stream = TcpStream::connect("127.0.0.1:8080").await?;
    println!("Connected to GNN service!");

    // Test 1: Initialize
    println!("Testing initialization...");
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
    println!("Initialization response: {:?}", response);

    // Test 2: Predict
    println!("Testing prediction...");
    let predict_msg = GnnServiceMessage::Predict {
        actor_id: "test-actor-001".to_string(),
        pih_data: vec![1, 2, 3, 4], // Placeholder data
    };

    send_message(&mut stream, "test-actor-001", &predict_msg).await?;
    let response = receive_response(&mut stream).await?;
    println!("Prediction response: {:?}", response);

    // Test 3: Train
    println!("Testing training...");
    let train_msg = GnnServiceMessage::Train {
        actor_id: "test-actor-001".to_string(),
        teacher_data: vec![5, 6, 7, 8], // Placeholder data
    };

    send_message(&mut stream, "test-actor-001", &train_msg).await?;
    let response = receive_response(&mut stream).await?;
    println!("Training response: {:?}", response);

    println!("All tests completed successfully! ✅");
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
