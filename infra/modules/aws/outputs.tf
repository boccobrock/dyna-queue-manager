output "alb_dns_name" {
  description = "DNS name of the Application Load Balancer."
  value       = aws_lb.this.dns_name
}

output "service_url" {
  description = "Base HTTP URL of the ALB-fronted ECS service."
  value       = "http://${aws_lb.this.dns_name}"
}

output "ecr_repository_url" {
  description = "URL of the ECR repository (null when create_ecr_repository is false)."
  value       = var.create_ecr_repository ? aws_ecr_repository.app[0].repository_url : null
}

output "ecs_cluster_name" {
  description = "Name of the ECS cluster."
  value       = aws_ecs_cluster.this.name
}

output "ecs_service_name" {
  description = "Name of the ECS Fargate service."
  value       = aws_ecs_service.this.name
}

output "task_role_arn" {
  description = "ARN of the ECS task IAM role."
  value       = aws_iam_role.ecs_task.arn
}

output "execution_role_arn" {
  description = "ARN of the ECS task execution IAM role."
  value       = aws_iam_role.ecs_execution.arn
}

output "log_group_name" {
  description = "Name of the CloudWatch Logs group."
  value       = aws_cloudwatch_log_group.this.name
}
