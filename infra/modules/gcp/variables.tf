variable "name_prefix" {
  description = "Resource name prefix (<project_name>-<environment>)."
  type        = string
}

variable "project_name" {
  description = "Project name used for image naming and labels."
  type        = string
  default     = "dyna-queue-manager"
}

variable "environment" {
  description = "Deployment environment name."
  type        = string
  default     = "dev"
}

variable "gcp_project_id" {
  description = "Google Cloud project ID."
  type        = string
}

variable "gcp_region" {
  description = "Google Cloud region for Cloud Run and Artifact Registry."
  type        = string
  default     = "us-central1"
}

variable "app_port" {
  description = "Container HTTP port exposed by Cloud Run."
  type        = number
  default     = 3000

  validation {
    condition     = var.app_port >= 1 && var.app_port <= 65535 && floor(var.app_port) == var.app_port
    error_message = "app_port must be an integer between 1 and 65535."
  }
}

variable "container_image" {
  description = "Optional full container image URI override. Defaults to Artifact Registry when empty."
  type        = string
  default     = ""
}

variable "image_tag" {
  description = "Container image tag when using the module Artifact Registry repository."
  type        = string
  default     = "latest"
}

variable "aws_region" {
  description = "AWS region passed to the container via AWS_REGION."
  type        = string
  default     = "us-east-1"
}

variable "aws_endpoint_url" {
  description = "Optional custom AWS SQS endpoint URL passed via AWS_ENDPOINT_URL."
  type        = string
  default     = ""
}

variable "enable_unauthenticated" {
  description = "Whether to allow unauthenticated HTTP invocations (allUsers)."
  type        = bool
  default     = false
}

variable "invoker_members" {
  description = "Optional IAM members granted roles/run.invoker on the Cloud Run service."
  type        = list(string)
  default     = []
}

variable "min_instances" {
  description = "Minimum Cloud Run container instances."
  type        = number
  default     = 0
}

variable "max_instances" {
  description = "Maximum Cloud Run container instances."
  type        = number
  default     = 3
}

variable "cpu" {
  description = "CPU limit for the Cloud Run container."
  type        = string
  default     = "1"
}

variable "memory" {
  description = "Memory limit for the Cloud Run container."
  type        = string
  default     = "512Mi"
}

variable "ingress" {
  description = "Cloud Run ingress setting."
  type        = string
  default     = "INGRESS_TRAFFIC_ALL"
}

variable "aws_access_key_secret_id" {
  description = "Optional Secret Manager secret ID holding AWS_ACCESS_KEY_ID."
  type        = string
  default     = ""
}

variable "aws_secret_key_secret_id" {
  description = "Optional Secret Manager secret ID holding AWS_SECRET_ACCESS_KEY."
  type        = string
  default     = ""
}

variable "labels" {
  description = "Labels applied to GCP resources."
  type        = map(string)
  default     = {}
}
