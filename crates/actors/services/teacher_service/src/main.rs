//! # Teacher Service Binary
//!
//! This is a standalone binary that runs the teacher service as a separate process.
//! It communicates with actors via TCP sockets for complete process isolation.

use tokio::net::{TcpListener, TcpStream};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use actors_teacher_service::{TeacherService, TeacherServiceMessage, TeacherServiceResponse};
use warp::Filter;
use tokio::task;

#[derive(Debug, Serialize, Deserialize)]
enum MessageType {
    Request,
    Response,
}

#[derive(Debug, Serialize, Deserialize)]
struct NetworkMessage {
    message_type: MessageType,
    actor_id: String,
    payload: Vec<u8>,
}

/// Handle a single client connection
async fn handle_client(mut socket: TcpStream, service: Arc<TeacherService>) {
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
            MessageType::Request => {
                let request: TeacherServiceMessage = match bincode::deserialize(&network_msg.payload) {
                    Ok(req) => req,
                    Err(e) => {
                        eprintln!("Failed to deserialize request: {}", e);
                        continue;
                    }
                };

                service.process_message(request).await
            }
            MessageType::Response => {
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
            message_type: MessageType::Response,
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

/// Start HTTP health check server
async fn start_health_server() -> Result<(), Box<dyn std::error::Error>> {
    let health_route = warp::path("health")
        .map(|| warp::reply::json(&serde_json::json!({"status": "healthy", "service": "teacher-service"})));

    let routes = health_route.with(warp::cors().allow_any_origin());

    println!("Starting HTTP health check server on port 8081");

    warp::serve(routes)
        .run(([0, 0, 0, 0], 8081))
        .await;

    Ok(())
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let tcp_addr = "127.0.0.1:8082"; // Teacher service TCP port (different from HTTP health check)

    println!("Starting Teacher service on {}", tcp_addr);

    let listener = TcpListener::bind(tcp_addr).await?;
    let service = Arc::new(TeacherService::new());

    println!("Teacher service listening for TCP connections on {}", tcp_addr);
    println!("Teacher service health check available at http://localhost:8081/health");

    // Start both HTTP health check server and TCP service server
    let tcp_service = task::spawn(async move {
        loop {
            let (socket, _) = listener.accept().await.unwrap();
            let service = Arc::clone(&service);

            tokio::spawn(async move {
                handle_client(socket, service).await;
            });
        }
    });

    let health_server = task::spawn(start_health_server());

    // Wait for either task to complete (they should run indefinitely)
    tokio::select! {
        _ = tcp_service => {},
        _ = health_server => {},
    }

    Ok(())
}
