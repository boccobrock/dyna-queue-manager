use reqwest;
use serde::{Deserialize, Serialize};
use tokio;

#[derive(Serialize)]
struct CreateQueueRequest {
    name: String,
}

#[derive(Deserialize)]
struct CreateQueueResponse {
    name: String,
    queue_url: String,
}

#[derive(Deserialize)]
struct HealthResponse {
    status: String,
    service: String,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Create HTTP client
    let client = reqwest::Client::new();
    
    // First check if the server is running
    let health_url = "http://localhost:3000/health";
    println!("Checking server health at {}", health_url);
    
    match client.get(health_url).send().await {
        Ok(response) => {
            if response.status().is_success() {
                println!("Server is running");
            } else {
                println!("Server not responding properly: {}", response.status());
                return Ok(());
            }
        }
        Err(e) => {
            println!("Failed to connect to server: {}", e);
            return Ok(());
        }
    }

    // Create some random queues
    let queues = vec![
        "queue-1".to_string(),
        "queue-2".to_string(),
        "my-fifo-queue.fifo".to_string(),
        "another-queue".to_string(),
        "test-queue.fifo".to_string(),
    ];

    for queue_name in queues {
        println!("Creating queue: {}", queue_name);
        
        let request = CreateQueueRequest {
            name: queue_name.clone(),
        };
        
        let url = "http://localhost:3000/queues";
        let response = client.post(url)
            .json(&request)
            .send()
            .await?;
            
        if response.status().is_success() {
            let response_data: CreateQueueResponse = response.json().await?;
            println!("Successfully created queue: {} (URL: {})", response_data.name, response_data.queue_url);
        } else {
            println!("Failed to create queue {}: {}", queue_name, response.status());
        }
    }

    println!("Done creating queues");

    Ok(())
}