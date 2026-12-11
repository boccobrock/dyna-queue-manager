# Deployment toggles
variable "enable_aws" {
  description = "Enable provisioning of the AWS ECS Fargate + ALB deployment."
  type        = bool
  default     = true
}

variable "enable_gcp" {
  description = "Enable provisioning of the Google Cloud Run deployment."
  type        = bool
  default     = false
}

# Shared naming & metadata
variable "project_name" {
  description = "Project name used as a prefix for provisioned cloud resources."
  type        = string
  default     = "dyna-queue-manager"
}

variable "environment" {
  description = "Deployment environment name (dev, staging, or prod)."
  type        = string
  default     = "dev"

  validation {
    condition     = contains(["dev", "staging", "prod"], var.environment)
    error_message = "environment must be one of: dev, staging, prod."
  }
}

variable "common_tags" {
  description = "Additional tags/labels merged onto all supported cloud resources."
  type        = map(string)
  default     = {}
}

# Container & runtime configuration
variable "container_image" {
  description = "Full container image URI override. When empty, uses the cloud-specific registry repository created by the module."
  type        = string
  default     = ""
}

variable "image_tag" {
  description = "Container image tag used when container_image is not explicitly overridden."
  type        = string
  default     = "latest"
}

variable "app_port" {
  description = "TCP port the dyna-queue-manager HTTP server listens on."
  type        = number
  default     = 3000

  validation {
    condition     = var.app_port >= 1 && var.app_port <= 65535 && floor(var.app_port) == var.app_port
    error_message = "app_port must be an integer between 1 and 65535."
  }
}

variable "aws_region" {
  description = "AWS region for ECS deployment and SQS SDK client calls."
  type        = string
  default     = "us-east-1"
}

variable "aws_endpoint_url" {
  description = "Optional custom AWS SQS endpoint URL (e.g., AWS Emulator or LocalStack). Left unset in production."
  type        = string
  default     = ""
}

# AWS pass-through configuration
variable "aws_create_vpc" {
  description = "Whether the AWS module should create a new VPC and public subnets."
  type        = bool
  default     = true
}

variable "aws_vpc_id" {
  description = "Existing AWS VPC ID to deploy into when aws_create_vpc is false."
  type        = string
  default     = ""
}

variable "aws_public_subnet_ids" {
  description = "Existing public subnet IDs for the ALB (and Fargate tasks when private_subnet_ids is empty) when aws_create_vpc is false."
  type        = list(string)
  default     = []
}

variable "aws_private_subnet_ids" {
  description = "Optional existing private subnet IDs for ECS Fargate tasks when aws_create_vpc is false."
  type        = list(string)
  default     = []
}

variable "aws_desired_count" {
  description = "Desired number of ECS Fargate tasks."
  type        = number
  default     = 1
}

variable "aws_task_cpu" {
  description = "CPU units allocated to the ECS Fargate task (e.g., 256, 512, 1024)."
  type        = number
  default     = 256
}

variable "aws_task_memory" {
  description = "Memory (MiB) allocated to the ECS Fargate task (e.g., 512, 1024, 2048)."
  type        = number
  default     = 512
}

variable "aws_allowed_cidr_blocks" {
  description = "CIDR blocks allowed to reach the AWS ALB HTTP listener."
  type        = list(string)
  default     = ["0.0.0.0/0"]
}

# GCP pass-through configuration
variable "gcp_project_id" {
  description = "Google Cloud project ID where Cloud Run and Artifact Registry resources are created."
  type        = string
  default     = ""
}

variable "gcp_region" {
  description = "Google Cloud region for Cloud Run and Artifact Registry."
  type        = string
  default     = "us-central1"
}

variable "gcp_enable_unauthenticated" {
  description = "Whether to grant roles/run.invoker to allUsers on the Cloud Run service."
  type        = bool
  default     = false
}

variable "gcp_min_instances" {
  description = "Minimum number of Cloud Run container instances."
  type        = number
  default     = 0
}

variable "gcp_max_instances" {
  description = "Maximum number of Cloud Run container instances."
  type        = number
  default     = 3
}

variable "gcp_aws_access_key_secret_id" {
  description = "Optional Secret Manager secret ID holding AWS_ACCESS_KEY_ID for Cloud Run."
  type        = string
  default     = ""
}

variable "gcp_aws_secret_key_secret_id" {
  description = "Optional Secret Manager secret ID holding AWS_SECRET_ACCESS_KEY for Cloud Run."
  type        = string
  default     = ""
}
