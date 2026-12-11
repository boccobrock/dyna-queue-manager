# Dyna Queue Manager

A containerized application for managing SQS queues with a REST API, built with Rust, Axum, and Tokio.

## Overview

Dyna Queue Manager is a containerized application that provides an HTTP API for managing AWS SQS queues. It supports both AWS and Google Cloud Platform deployments and includes all necessary Terraform infrastructure as code.

## Features

- REST API endpoints for queue management
- Containerized deployment with Docker
- Multi-cloud support (AWS & GCP)
- Infrastructure as Code using OpenTofu/Terraform
- Built with Rust (axum, tokio, aws-sdk-sqs)

## Application Architecture

### HTTP Endpoints
- `GET /health` → Health check endpoint
- `POST /queues` → Create SQS queues
- `GET /status` → Read queue status

### Runtime Configuration
- `BIND_ADDR`: HTTP bind address (defaults to `127.0.0.1`; must be `0.0.0.0` in containers)
- `PORT`: HTTP listen port (defaults to `3000`)
- `AWS_REGION`: AWS region for SQS operations
- `AWS_ENDPOINT_URL`: Optional custom SQS endpoint (e.g., AWS Emulator or LocalStack)

## Terraform Infrastructure

### AWS Deployment
The AWS deployment creates:
- VPC with public subnets
- Application Load Balancer
- ECS Fargate service
- ECR container registry
- IAM roles with least privilege SQS access
- CloudWatch logs for container logging

### GCP Deployment
The GCP deployment creates:
- Cloud Run v2 service
- Artifact Registry for container images
- IAM roles for GCP service account
- Secret Manager integration for AWS credentials

## Prerequisites

- Docker
- OpenTofu (v1.13.9) or Terraform
- AWS credentials (when deploying to AWS)
- GCP credentials (when deploying to GCP)

## Getting Started

### Building the Container

```bash
# Build the container image
docker build -t dyna-queue-manager:latest .
```

### Terraform Setup

#### AWS Setup
1. Initialize Terraform:
```bash
tofu -chdir=infra init
```

2. Plan the deployment:
```bash
tofu -chdir=infra plan
```

3. Apply the deployment:
```bash
tofu -chdir=infra apply
```

#### GCP Setup
1. Initialize Terraform:
```bash
tofu -chdir=infra init
```

2. Plan the deployment:
```bash
tofu -chdir=infra plan
```

3. Apply the deployment:
```bash
tofu -chdir=infra apply
```

## Configuration

### Terraform Variables

For AWS:
- `enable_aws` (boolean, default true)
- `enable_gcp` (boolean, default false)
- `aws_region` (string, default "us-east-1")
- `project_name` (string, default "dyna-queue-manager")
- `environment` (string, default "dev")

For GCP:
- `enable_gcp` (boolean, default false)
- `gcp_project_id` (string, required)
- `gcp_region` (string, default "us-central1")

## Testing

Run tests to validate the Terraform modules:
```bash
tofu -chdir=infra test
tofu -chdir=infra/modules/aws/test
tofu -chdir=infra/modules/gcp/test
```

## Deployment

### Local Development
```bash
# Run in development mode
docker run -p 3000:3000 dyna-queue-manager:latest
```

### Production
```bash
# Build for production
docker build -t dyna-queue-manager:prod .
```

## License

This project is licensed under the MIT License.