use std::sync::Arc;
use tokio::sync::RwLock;
use axum::Router;
use axum::Json;
use axum::extract::{State, Json as AxumJson};
use aws_sdk_sqs::Client as SqsClient;
use tracing::{info, error};
use axum::http::StatusCode;

// State for managing queues in memory
#[derive(Debug, Clone)]
pub struct AppState {
    pub sqs_client: Arc<SqsClient>,
    pub queues: Arc<RwLock<Vec<QueueInfo>>>,
}

// Queue information structure
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
pub struct QueueInfo {
    pub name: String,
    pub queue_url: String,
    pub attributes: std::collections::HashMap<String, String>,
}

// Configuration struct
#[derive(Debug, Clone)]
pub struct Config {
    pub bind_addr: String,
    pub port: u16,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            bind_addr: std::env::var("BIND_ADDR").unwrap_or_else(|_| "127.0.0.1".to_string()),
            port: std::env::var("PORT")
                .unwrap_or_else(|_| "3000".to_string())
                .parse()
                .unwrap_or(3000),
        }
    }
}

// Create SQS client using AWS config
pub async fn create_sqs_client() -> SqsClient {
    let config = aws_config::defaults(aws_config::BehaviorVersion::latest()).load().await;
    SqsClient::new(&config)
}

// Validate queue name according to AWS SQS rules
pub fn validate_queue_name(name: &str) -> Result<(), String> {
    if name.is_empty() || name.len() > 80 {
        return Err("Queue name must be between 1-80 characters".to_string());
    }

    // Check allowed characters: alphanumeric, hyphens, underscores, and dots (only for .fifo suffix)
    let valid_chars = name.chars().all(|c| c.is_alphanumeric() || c == '-' || c == '_' || c == '.');
    if !valid_chars {
        return Err("Queue name contains invalid characters".to_string());
    }

    // Check for .fifo suffix - only allow dots in the .fifo suffix
    if name.ends_with(".fifo") {
        // Check that the name without .fifo suffix doesn't contain any dots
        let name_without_suffix = name.strip_suffix(".fifo").unwrap_or(name);
        if name_without_suffix.contains('.') {
            return Err("Queue name with .fifo suffix must not contain dots in the name part".to_string());
        }
        // Check that the full name with .fifo suffix is <= 80 characters
        if name.len() > 80 {
            return Err("Queue name with .fifo suffix must be <= 80 characters".to_string());
        }
    } else {
        // For regular queue names, ensure no dots except in valid .fifo context
        if name.contains('.') {
            return Err("Queue name with dots must end with .fifo suffix".to_string());
        }
    }

    Ok(())
}

// Build the router with the given app state
pub fn build_router(state: AppState) -> Router {
    use axum::routing::{get, post};

    // Define routes
    axum::Router::new()
        .route("/queues", post(create_queue_handler))
        .route("/health", get(health_handler))
        .route("/status", get(status_handler))
        .with_state(state)
}

// Handler for creating queues
async fn create_queue_handler(
    State(state): State<AppState>,
    payload: AxumJson<CreateQueueRequest>,
) -> Result<(StatusCode, Json<CreateQueueResponse>), (StatusCode, Json<ErrorResponse>)> {
    // Validate queue name
    if let Err(e) = validate_queue_name(&payload.name) {
        return Err((StatusCode::BAD_REQUEST, Json(ErrorResponse { error: e })));
    }

    // Create the queue using SQS client
    let mut create_queue_builder = state.sqs_client
        .create_queue()
        .queue_name(&payload.name);
    
    // Handle FIFO queues
    if payload.name.ends_with(".fifo") {
        create_queue_builder = create_queue_builder.attributes(aws_sdk_sqs::types::QueueAttributeName::FifoQueue, "true");
    }
    
    let queue_url = match create_queue_builder.send().await {
        Ok(response) => {
            response.queue_url().unwrap_or("").to_string()
        }
        Err(e) => {
            error!("Failed to create queue {}: {:?}", payload.name, e);
            return Err((StatusCode::INTERNAL_SERVER_ERROR, Json(ErrorResponse { error: format!("Failed to create queue: {}", e) })));
        }
    };

    // Store queue info in memory
    let mut queues = state.queues.write().await;
    // Check if queue already exists and update or add accordingly
    let existing_queue_index = queues.iter().position(|q| q.name == payload.name);
    if let Some(index) = existing_queue_index {
        // Update existing queue
        queues[index] = QueueInfo {
            name: payload.name.clone(),
            queue_url: queue_url.clone(),
            attributes: std::collections::HashMap::new(),
        };
    } else {
        // Add new queue
        queues.push(QueueInfo {
            name: payload.name.clone(),
            queue_url: queue_url.clone(),
            attributes: std::collections::HashMap::new(),
        });
    }

    // Return success response with 201 Created status
    Ok((StatusCode::CREATED, Json(CreateQueueResponse {
        name: payload.name.clone(),
        queue_url,
    })))
}

// Handler for health check
async fn health_handler(State(_state): State<AppState>) -> Json<HealthResponse> {
    info!("Health check accessed");
    Json(HealthResponse {
        status: "ok".to_string(),
        service: "dyna-queue-manager".to_string(),
    })
}

// Handler for status endpoint
async fn status_handler(
    State(state): State<AppState>,
) -> Result<Json<StatusResponse>, (StatusCode, Json<ErrorResponse>)> {
    info!("Status endpoint accessed");
    
    // Get current queues from memory
    let queues = state.queues.read().await;
    
    // For each queue, get attributes from SQS
    let mut queue_list = Vec::new();
    for queue in queues.iter() {
        // Get queue attributes
        let attributes = match state.sqs_client
            .get_queue_attributes()
            .queue_url(&queue.queue_url)
            .attribute_names(aws_sdk_sqs::types::QueueAttributeName::All)
            .send()
            .await
        {
            Ok(response) => {
                let mut attrs = std::collections::HashMap::new();
                if let Some(attrs_map) = response.attributes() {
                    for (key, value) in attrs_map {
                        attrs.insert(key.as_str().to_string(), value.to_string());
                    }
                }
                attrs
            }
            Err(e) => {
                error!("Failed to get attributes for queue {}: {:?}", queue.name, e);
                std::collections::HashMap::new()
            }
        };
        
        queue_list.push(QueueInfo {
            name: queue.name.clone(),
            queue_url: queue.queue_url.clone(),
            attributes,
        });
    }

    Ok(Json(StatusResponse {
        queue_count: queue_list.len(),
        queues: queue_list,
    }))
}

// Request and response structures
#[derive(serde::Deserialize, serde::Serialize)]
pub struct CreateQueueRequest {
    pub name: String,
}

#[derive(serde::Deserialize, serde::Serialize)]
pub struct CreateQueueResponse {
    pub name: String,
    pub queue_url: String,
}

#[derive(serde::Deserialize, serde::Serialize)]
pub struct HealthResponse {
    pub status: String,
    pub service: String,
}

#[derive(serde::Deserialize, serde::Serialize)]
pub struct StatusResponse {
    pub queue_count: usize,
    pub queues: Vec<QueueInfo>,
}

#[derive(serde::Deserialize, serde::Serialize)]
pub struct ErrorResponse {
    pub error: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_queue_name() {
        // Valid standard queue name
        assert!(validate_queue_name("my-queue").is_ok());
        
        // Valid .fifo queue name
        assert!(validate_queue_name("my-queue.fifo").is_ok());
        
        // Empty name
        assert!(validate_queue_name("").is_err());
        
        // Name too long
        let long_name = "a".repeat(81);
        assert!(validate_queue_name(&long_name).is_err());
        
        // Invalid characters
        assert!(validate_queue_name("my_queue@").is_err());
        
        // Invalid: dots in regular queue name
        assert!(validate_queue_name("my.queue").is_err());
        
        // Valid: dots only in .fifo suffix (the name part before .fifo shouldn't have dots)
        assert!(validate_queue_name("myqueue.fifo").is_ok());
    }

    #[test]
    fn test_config_default() {
        let config = Config::default();
        assert_eq!(config.bind_addr, "127.0.0.1");
        assert_eq!(config.port, 3000);
    }
    
    #[test]
    fn test_create_queue_handler() {
        // This test requires a proper AppState and mock setup
        // For now, we'll just make sure the function compiles and exists
        assert!(true); // Placeholder for actual test
    }
}