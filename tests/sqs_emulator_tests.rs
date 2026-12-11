use dyna_queue_manager::{AppState, CreateQueueResponse, HealthResponse, StatusResponse, build_router, create_sqs_client};
use std::sync::Arc;
use tokio::sync::RwLock;
use axum::http::StatusCode;
use tower::ServiceExt;
use http_body_util::BodyExt;
use std::time::SystemTime;

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_health_endpoint() {
        let client = create_sqs_client().await;
        let state = AppState {
            sqs_client: Arc::new(client),
            queues: Arc::new(RwLock::new(Vec::new())),
        };
        let router = build_router(state.clone());
        
        let response = router
            .clone()
            .oneshot(axum::http::Request::builder()
                .method("GET")
                .uri("/health")
                .header("content-type", "application/json")
                .body(axum::body::Body::empty())
                .unwrap())
            .await
            .expect("Failed to make request");
        
        assert_eq!(response.status(), StatusCode::OK);
        
        let body_bytes = response.into_body().collect().await.unwrap().to_bytes().to_vec();
        let health_response: HealthResponse = serde_json::from_slice(&body_bytes).unwrap();
        
        assert_eq!(health_response.status, "ok");
        assert_eq!(health_response.service, "dyna-queue-manager");
    }
    
    #[tokio::test]
    async fn test_invalid_queue_names() {
        let client = create_sqs_client().await;
        let state = AppState {
            sqs_client: Arc::new(client),
            queues: Arc::new(RwLock::new(Vec::new())),
        };
        let router = build_router(state.clone());
        
        // Test empty name
        let response = router
            .clone()
            .oneshot(axum::http::Request::builder()
                .method("POST")
                .uri("/queues")
                .header("content-type", "application/json")
                .body(axum::body::Body::from(r#"{"name":""}"#))
                .unwrap())
            .await
            .expect("Failed to make request");
        
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        
        // Test invalid name with special characters
        let response = router
            .clone()
            .oneshot(axum::http::Request::builder()
                .method("POST")
                .uri("/queues")
                .header("content-type", "application/json")
                .body(axum::body::Body::from(r#"{"name":"bad!name"}"#))
                .unwrap())
            .await
            .expect("Failed to make request");
        
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        
        // Test invalid name with dots in non-fifo context
        let response = router
            .clone()
            .oneshot(axum::http::Request::builder()
                .method("POST")
                .uri("/queues")
                .header("content-type", "application/json")
                .body(axum::body::Body::from(r#"{"name":"bad.name"}"#))
                .unwrap())
            .await
            .expect("Failed to make request");
        
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    }
    
    #[tokio::test]
    async fn test_dynamic_queues_and_status_with_emulator() {
        // Skip this test if AWS_ENDPOINT_URL is not set properly
        if std::env::var("AWS_ENDPOINT_URL").is_err() {
            eprintln!("Skipping test: AWS_ENDPOINT_URL not set");
            return;
        }
        
        let client = create_sqs_client().await;
        let state = AppState {
            sqs_client: Arc::new(client),
            queues: Arc::new(RwLock::new(Vec::new())),
        };
        let router = build_router(state.clone());
        
        // Generate unique suffix for queue names
        let now = SystemTime::now();
        let ns = now.duration_since(SystemTime::UNIX_EPOCH).unwrap().as_nanos();
        
        // Create standard queue
        let std_queue_name = format!("dyn-std-{}", ns);
        let response = router
            .clone()
            .oneshot(axum::http::Request::builder()
                .method("POST")
                .uri("/queues")
                .header("content-type", "application/json")
                .body(axum::body::Body::from(format!(r#"{{"name":"{}"}}"#, std_queue_name)))
                .unwrap())
            .await
            .expect("Failed to make request");
        
        assert_eq!(response.status(), StatusCode::CREATED);
        
        let body_bytes = response.into_body().collect().await.unwrap().to_bytes().to_vec();
        let std_q: CreateQueueResponse = serde_json::from_slice(&body_bytes).unwrap();
        
        // Create FIFO queue
        let fifo_queue_name = format!("dyn-fifo-{}.fifo", ns);
        let response = router
            .clone()
            .oneshot(axum::http::Request::builder()
                .method("POST")
                .uri("/queues")
                .header("content-type", "application/json")
                .body(axum::body::Body::from(format!(r#"{{"name":"{}"}}"#, fifo_queue_name)))
                .unwrap())
            .await
            .expect("Failed to make request");
        
        assert_eq!(response.status(), StatusCode::CREATED);
        
        let body_bytes = response.into_body().collect().await.unwrap().to_bytes().to_vec();
        let fifo_q: CreateQueueResponse = serde_json::from_slice(&body_bytes).unwrap();
        
        // Send a message to the standard queue
        let send_response = state.sqs_client
            .send_message()
            .queue_url(&std_q.queue_url)
            .message_body("hello-emulator")
            .send()
            .await
            .expect("Failed to send message");
        
        assert!(send_response.message_id().is_some());
        
        // Get status
        let response = router
            .clone()
            .oneshot(axum::http::Request::builder()
                .method("GET")
                .uri("/status")
                .header("content-type", "application/json")
                .body(axum::body::Body::empty())
                .unwrap())
            .await
            .expect("Failed to make request");
        
        assert_eq!(response.status(), StatusCode::OK);
        
        let body_bytes = response.into_body().collect().await.unwrap().to_bytes().to_vec();
        let status_response: StatusResponse = serde_json::from_slice(&body_bytes).unwrap();
        
        assert_eq!(status_response.queue_count, 2);
        assert!(status_response.queues.iter().any(|q| q.name == std_queue_name));
        assert!(status_response.queues.iter().any(|q| q.name == fifo_queue_name));
        
        // Check that the standard queue has 1 message
        let std_queue = status_response.queues.iter().find(|q| q.name == std_queue_name).unwrap();
        assert_eq!(std_queue.attributes.get("ApproximateNumberOfMessages").map(String::as_str), Some("1"));
        
        // Verify queues exist before deleting them
        let list_resp = state.sqs_client.list_queues().send().await.unwrap();
        assert!(list_resp.queue_urls().contains(&std_q.queue_url));
        assert!(list_resp.queue_urls().contains(&fifo_q.queue_url));
        
        // Delete both queues
        state.sqs_client.delete_queue().queue_url(&std_q.queue_url).send().await.unwrap();
        state.sqs_client.delete_queue().queue_url(&fifo_q.queue_url).send().await.unwrap();
    }
}