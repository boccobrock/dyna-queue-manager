output "aws_alb_dns_name" {
  description = "DNS name of the AWS Application Load Balancer (null when AWS is disabled)."
  value       = var.enable_aws ? module.aws[0].alb_dns_name : null
}

output "aws_service_url" {
  description = "Base HTTP URL for the AWS ECS service behind the ALB (null when AWS is disabled)."
  value       = var.enable_aws ? module.aws[0].service_url : null
}

output "aws_ecr_repository_url" {
  description = "URL of the AWS ECR repository for dyna-queue-manager (null when AWS is disabled)."
  value       = var.enable_aws ? module.aws[0].ecr_repository_url : null
}

output "aws_ecs_cluster_name" {
  description = "Name of the AWS ECS cluster (null when AWS is disabled)."
  value       = var.enable_aws ? module.aws[0].ecs_cluster_name : null
}

output "aws_ecs_service_name" {
  description = "Name of the AWS ECS Fargate service (null when AWS is disabled)."
  value       = var.enable_aws ? module.aws[0].ecs_service_name : null
}

output "gcp_service_url" {
  description = "HTTPS URL of the Google Cloud Run service (null when GCP is disabled)."
  value       = var.enable_gcp ? module.gcp[0].service_url : null
}

output "gcp_artifact_registry_url" {
  description = "URL of the Google Artifact Registry Docker repository (null when GCP is disabled)."
  value       = var.enable_gcp ? module.gcp[0].artifact_registry_url : null
}

output "gcp_service_account_email" {
  description = "Email of the GCP service account attached to Cloud Run (null when GCP is disabled)."
  value       = var.enable_gcp ? module.gcp[0].service_account_email : null
}
