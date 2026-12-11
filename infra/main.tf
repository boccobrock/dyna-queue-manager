locals {
  name_prefix = "${var.project_name}-${var.environment}"

  common_tags = merge(
    {
      Project     = var.project_name
      Environment = var.environment
      ManagedBy   = "opentofu"
    },
    var.common_tags,
  )

  # GCP labels only allow lowercase letters, digits, underscores, and hyphens.
  common_labels = {
    for k, v in local.common_tags :
    lower(replace(k, "/[^a-zA-Z0-9_-]/", "-")) => lower(replace(v, "/[^a-zA-Z0-9_-]/", "-"))
  }
}

module "aws" {
  source = "./modules/aws"
  count  = var.enable_aws ? 1 : 0

  name_prefix         = local.name_prefix
  project_name        = var.project_name
  environment         = var.environment
  aws_region          = var.aws_region
  aws_endpoint_url    = var.aws_endpoint_url
  app_port            = var.app_port
  container_image     = var.container_image
  image_tag           = var.image_tag
  create_vpc          = var.aws_create_vpc
  vpc_id              = var.aws_vpc_id
  public_subnet_ids   = var.aws_public_subnet_ids
  private_subnet_ids  = var.aws_private_subnet_ids
  desired_count       = var.aws_desired_count
  task_cpu            = var.aws_task_cpu
  task_memory         = var.aws_task_memory
  allowed_cidr_blocks = var.aws_allowed_cidr_blocks
  tags                = local.common_tags
}

module "gcp" {
  source = "./modules/gcp"
  count  = var.enable_gcp ? 1 : 0

  name_prefix              = local.name_prefix
  project_name             = var.project_name
  environment              = var.environment
  gcp_project_id           = var.gcp_project_id
  gcp_region               = var.gcp_region
  app_port                 = var.app_port
  container_image          = var.container_image
  image_tag                = var.image_tag
  aws_region               = var.aws_region
  aws_endpoint_url         = var.aws_endpoint_url
  enable_unauthenticated   = var.gcp_enable_unauthenticated
  min_instances            = var.gcp_min_instances
  max_instances            = var.gcp_max_instances
  aws_access_key_secret_id = var.gcp_aws_access_key_secret_id
  aws_secret_key_secret_id = var.gcp_aws_secret_key_secret_id
  labels                   = local.common_labels
}
