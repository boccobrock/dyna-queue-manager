variable "name_prefix" {
  description = "Resource name prefix (<project_name>-<environment>)."
  type        = string
}

variable "project_name" {
  description = "Project name for resource naming and tagging."
  type        = string
  default     = "dyna-queue-manager"
}

variable "environment" {
  description = "Deployment environment name."
  type        = string
  default     = "dev"
}

variable "aws_region" {
  description = "AWS region for ECS and SQS."
  type        = string
  default     = "us-east-1"
}

variable "aws_endpoint_url" {
  description = "Optional custom AWS SQS endpoint URL."
  type        = string
  default     = ""
}

variable "app_port" {
  description = "Container and target group port for dyna-queue-manager."
  type        = number
  default     = 3000

  validation {
    condition     = var.app_port >= 1 && var.app_port <= 65535 && floor(var.app_port) == var.app_port
    error_message = "app_port must be an integer between 1 and 65535."
  }
}

variable "container_image" {
  description = "Optional full container image URI override. Defaults to the module ECR repository when empty."
  type        = string
  default     = ""
}

variable "image_tag" {
  description = "Container image tag when using the module ECR repository."
  type        = string
  default     = "latest"
}

variable "create_ecr_repository" {
  description = "Whether to provision an ECR repository for dyna-queue-manager."
  type        = bool
  default     = true
}

variable "create_vpc" {
  description = "Whether to create a dedicated VPC and public subnets."
  type        = bool
  default     = true
}

variable "vpc_id" {
  description = "Existing VPC ID when create_vpc is false."
  type        = string
  default     = ""
}

variable "public_subnet_ids" {
  description = "Existing public subnet IDs for the ALB when create_vpc is false."
  type        = list(string)
  default     = []
}

variable "private_subnet_ids" {
  description = "Optional existing private subnet IDs for ECS tasks when create_vpc is false."
  type        = list(string)
  default     = []
}

variable "desired_count" {
  description = "Desired number of ECS Fargate tasks."
  type        = number
  default     = 1
}

variable "task_cpu" {
  description = "CPU units allocated to the ECS Fargate task."
  type        = number
  default     = 256
}

variable "task_memory" {
  description = "Memory (MiB) allocated to the ECS Fargate task."
  type        = number
  default     = 512
}

variable "allowed_cidr_blocks" {
  description = "CIDR blocks permitted to access the ALB HTTP listener."
  type        = list(string)
  default     = ["0.0.0.0/0"]
}

variable "log_retention_days" {
  description = "CloudWatch Logs retention period in days."
  type        = number
  default     = 14
}

variable "sqs_queue_arn_pattern" {
  description = "Optional SQS queue ARN pattern for the ECS task role policy. Defaults to all queues in the current account and region."
  type        = string
  default     = ""
}

variable "tags" {
  description = "Tags applied to all taggable AWS resources."
  type        = map(string)
  default     = {}
}
