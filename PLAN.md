# Dynamic SQS Queue Manager - Phase 1: Architecture and Execution Plan

## Overview
This document outlines the architecture and execution plan for the Dynamic SQS Queue Manager project, designed to dynamically create and manage SQS queues via an HTTP API.

## Backend (Rust HTTP Service)

### Technology Stack
- **Language**: Rust
- **Framework**: tokio + axum
- **AWS SDK**: aws-sdk-sqs + aws-config
- **Configuration**: Environment variables for AWS endpoints, regions, and credentials

### Configuration
- **HTTP Bind Address/Port**: Configurable via `BIND_ADDR` and `PORT` environment variables (default: 127.0.0.1:3000)
- **AWS SDK Configuration**: Standard environment variables for AWS configuration:
  - `AWS_ENDPOINT_URL` (for connecting to AWS Emulator)
  - `AWS_REGION` 
  - AWS credentials via standard AWS credential chain
  - `SSL_CERT_FILE` / `TLS_CA_BUNDLE` support for secure connections

### Endpoints

#### POST /queues
- **Purpose**: Dynamically create SQS queues
- **Request Body**: JSON `{ "name": "<queue-name>" }`
- **Validation**: 
  - Queue name must follow SQS naming rules
  - Name length must be between 1-80 characters
  - Only alphanumeric characters, hyphens, and underscores allowed
- **Response**: 
  - Status code 201 Created with queue metadata (name, queue_url)
  - Status code 400 Bad Request for validation errors
  - Status code 500 Internal Server Error for SQS errors

#### GET /health
- **Purpose**: Health check endpoint
- **Response**: JSON health status (200 OK when service is healthy)
- **Optional**: SQS connectivity verification

#### GET /status
- **Purpose**: Status endpoint returning current queues and attributes
- **Response**: JSON list of queues with name, url, and live SQS attributes:
  - ApproximateNumberOfMessages
  - ApproximateNumberOfMessagesNotVisible
  - Other relevant queue attributes via GetQueueAttributes

### Module Layout
- `src/main.rs`: Main application entry point
- `src/lib.rs`: Shared modules for:
  - Config handling
  - HTTP handlers
  - SQS client initialization
  - State management and error handling
- Both binary and integration tests can reuse the router/app builder

## AWS Emulator Setup (Phase 3)

### Environment Facts
- **Platform**: Arch Linux x86_64 (glibc 2.44)
- **Docker**: Not available
- **Tools**: `aws` CLI v2, `curl`, `ar`, `bsdtar`, `cargo`, `rustc` installed

### Setup Plan
1. **Download AWS Emulator**: 
   - Download latest `aws-emulator` package from `https://downloads.aws.com/aws-emulator/packages/aws-emulator/LTS/latest/aws-emulator_amd64.deb`
   - Save to temporary directory

2. **Extract and Install**:
   - Extract `.deb` package using `ar` and `bsdtar`
   - Install to `~/.local/aws-emulator/` directory

3. **Run Emulator**:
   - Start emulator on `127.0.0.1:9297` with `-t off` flag
   - Run in background with proper process management

4. **Verify Setup**:
   - Wait for emulator health check at `https://127.0.0.1:9297/__admin/health`
   - Create environment configuration file at `~/.aws/emulator/9297.env`
   - Set SSL_CERT_FILE to point to CA certificate
   - Verify with `aws sts get-caller-identity` showing account `000000000000`
   - Verify with `aws sqs` smoke check

5. **Configuration Management**:
   - Ensure per-run emulator credentials/config/ca.pem are never committed to git
   - Include `.gitignore` guidance for emulator files

## Tests Using AWS Emulator (Phase 4)

### Unit Tests
- Validation logic for queue names
- Handler logic for routing
- Routing tests

### Integration Tests
- Start queue manager app/router
- Call `GET /health` endpoint
- Call `POST /queues` with multiple dynamic queue names
- Verify `GET /status` reflects queues and attributes
- Verify queues actually exist via `aws-sdk-sqs` or `aws sqs`

## Implementation Strategy

1. **Phase 1**: Create architecture and execution plan (this document)
2. **Phase 2**: Implement backend with Rust HTTP service using tokio + axum + aws-sdk-sqs + aws-config
3. **Phase 3**: Setup AWS Emulator in user space without sudo
4. **Phase 4**: Implement unit and integration tests

## Key Considerations
- All configuration should be environment-variable driven
- Proper error handling for SQS operations
- Modular code structure for reusability between binary and tests
- Secure connection support for emulator integration