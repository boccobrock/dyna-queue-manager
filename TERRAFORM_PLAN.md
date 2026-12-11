# Terraform / OpenTofu Deployment Plan — `dyna-queue-manager`

## 1. Application & Environment Baseline

- **Application**: `dyna-queue-manager` (`Cargo.toml`, `edition = "2024"`, `axum = "0.7"`, `tokio = "1"`, `aws-config = "1"`, `aws-sdk-sqs = "1"`).
- **Runtime Configuration** (`src/lib.rs`, `src/main.rs`):
  - `BIND_ADDR`: HTTP bind address (defaults to `127.0.0.1`; **must be `0.0.0.0`** in containers).
  - `PORT`: HTTP listen port (defaults to `3000`; configurable via `var.app_port`).
  - `AWS_REGION`: AWS region used by `aws_config::defaults(...)` for `SqsClient`.
  - `AWS_ENDPOINT_URL`: Optional custom SQS endpoint (e.g., AWS Emulator or LocalStack).
  - AWS Credentials: Standard AWS SDK credential chain (ECS Task Role on AWS; Secret Manager credentials or AWS Workload Identity Federation on GCP).
- **HTTP Endpoints** (`build_router` in `src/lib.rs`):
  - `GET /health` → `200 OK` JSON `{"status":"ok","service":"dyna-queue-manager"}` (used for ALB / Cloud Run health probes).
  - `POST /queues` → Creates an SQS queue (`sqs:CreateQueue`).
  - `GET /status` → Reads in-memory queue list and queries `sqs:GetQueueAttributes`.
- **IaC Toolchain**:
  - OpenTofu `v1.13.9` (`tofu`) on `linux_amd64` (`terraform` binary is not installed).
  - All HCL targets OpenTofu >= 1.6 compatibility and uses native `tofu fmt`, `tofu validate`, and `tofu test` (`mock_provider`).

---

## 2. Repository & Terraform Layout (Phase 2)

### 2.1 Root `Dockerfile`

Create `/home/jeff/code/dyna-queue-manager/Dockerfile` as a multi-stage build:

1. **Builder stage (`rust:1-slim-bookworm` or pinned `rust:1.86-slim-bookworm`, Rust >= 1.85 required for `edition = "2024"`)**:
   - `WORKDIR /app`
   - Copy `Cargo.toml`, `Cargo.lock`, and a dummy `src/main.rs` first to cache dependency compilation (`cargo build --release --locked`), or copy `Cargo.toml`, `Cargo.lock`, `src/` cleanly (excluding `queue-tester/` and `target/`).
   - Build release binary: `cargo build --release --locked --bin dyna-queue-manager`.
2. **Runtime stage (`debian:bookworm-slim`)**:
   - Install `ca-certificates` (`apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/*`) so `aws-sdk-sqs` TLS connections succeed.
   - Create non-root user/group (`useradd --system --uid 10001 --create-home appuser`).
   - Copy binary from builder: `/app/target/release/dyna-queue-manager` → `/usr/local/bin/dyna-queue-manager`.
   - Set runtime defaults:
     - `ENV BIND_ADDR=0.0.0.0 PORT=3000 RUST_LOG=info`
     - `EXPOSE 3000`
     - `USER 10001:10001`
     - `ENTRYPOINT ["/usr/local/bin/dyna-queue-manager"]`
3. Optional `.dockerignore` (recommended if creating image builds): exclude `target/`, `.git/`, `infra/`, `queue-tester/`, `*.pem`, `*.env`.

### 2.2 `infra/` Directory Structure

```text
infra/
├── versions.tf
├── variables.tf
├── main.tf
├── outputs.tf
├── terraform.tfvars.example
├── tests/
│   └── root.tftest.hcl
└── modules/
    ├── aws/
    │   ├── versions.tf
    │   ├── variables.tf
    │   ├── main.tf
    │   ├── outputs.tf
    │   └── tests/
    │       └── aws.tftest.hcl
    └── gcp/
        ├── versions.tf
        ├── variables.tf
        ├── main.tf
        ├── outputs.tf
        └── tests/
            └── gcp.tftest.hcl
```

#### Root Module Design (`infra/`)

- **`infra/versions.tf`**:
  - `required_version = ">= 1.6.0"`
  - `required_providers`:
    - `aws = { source = "hashicorp/aws", version = "~> 5.0" }`
    - `google = { source = "hashicorp/google", version = "~> 6.0" }`
  - Configure `provider "aws" { region = var.aws_region }` and `provider "google" { project = var.gcp_project_id, region = var.gcp_region }`.
- **`infra/variables.tf`**:
  - Deployment toggles: `enable_aws` (`bool`, default `true`), `enable_gcp` (`bool`, default `false`).
  - Shared naming & metadata: `project_name` (`string`, default `"dyna-queue-manager"`), `environment` (`string`, default `"dev"`, validated), `common_tags` (`map(string)`, default `{}`).
  - Container & runtime: `container_image` (`string`, default `""` — overrides registry repo image when set), `image_tag` (`string`, default `"latest"`), `app_port` (`number`, default `3000`, validated `1..65535`), `aws_region` (`string`, default `"us-east-1"`), `aws_endpoint_url` (`string`, default `""`).
  - Pass-through AWS network/capacity options: `aws_vpc_id`, `aws_public_subnet_ids`, `aws_private_subnet_ids`, `aws_create_vpc` (`bool`), `aws_desired_count`, `aws_task_cpu`, `aws_task_memory`, `aws_allowed_cidr_blocks`.
  - Pass-through GCP options: `gcp_project_id`, `gcp_region` (`default = "us-central1"`), `gcp_enable_unauthenticated` (`bool`, default `false`), `gcp_min_instances`, `gcp_max_instances`, `gcp_aws_access_key_secret_id`, `gcp_aws_secret_key_secret_id`.
- **`infra/main.tf`**:
  - `locals` computing normalized `name_prefix = "${var.project_name}-${var.environment}"` and merged tags/labels.
  - `module "aws"` gated with `count = var.enable_aws ? 1 : 0`.
  - `module "gcp"` gated with `count = var.enable_gcp ? 1 : 0`.
- **`infra/outputs.tf`**:
  - Conditional outputs returning `null` when disabled:
    - `aws_alb_dns_name`, `aws_service_url`, `aws_ecr_repository_url`, `aws_ecs_cluster_name`, `aws_ecs_service_name`
    - `gcp_service_url`, `gcp_artifact_registry_url`, `gcp_service_account_email`
- **`infra/terraform.tfvars.example`**:
  - Safe placeholder configuration showing single-cloud and multi-cloud toggles, `app_port = 3000`, `aws_region`, `gcp_project_id`, and optional `aws_endpoint_url`.

### 2.3 `.gitignore` Additions

Append Terraform/OpenTofu ignore rules to `/home/jeff/code/dyna-queue-manager/.gitignore`:

```gitignore
# OpenTofu / Terraform
**/.terraform/
*.tfstate
*.tfstate.*
crash.log
crash.*.log
*.tfvars
*.tfvars.json
!*.tfvars.example
override.tf
override.tf.json
*_override.tf
*_override.tf.json
.terraformrc
terraform.rc
```

- **`.terraform.lock.hcl` policy**:
  - Track `infra/.terraform.lock.hcl` in git to pin provider checksums and versions across environments.
  - Ignore standalone module lockfiles (`infra/modules/*/.terraform.lock.hcl`) if generated during local module-level `tofu init` / `tofu test` runs (or run module tests without committing nested lockfiles).

---

## 3. AWS Deployment HCL (`infra/modules/aws/`) (Phase 3)

### 3.1 Resources to Provision

1. **Networking & Security Groups**:
   - **VPC / Subnets**: Configurable via `create_vpc` (`bool`, default `true` when deploying standalone, or `false` when passing `vpc_id`, `public_subnet_ids`, and `private_subnet_ids`). When `create_vpc = true`, provision `aws_vpc`, 2 public subnets (`aws_subnet.public`), `aws_internet_gateway`, and `aws_route_table` / associations for ALB + Fargate (`assign_public_ip = true` when no NAT gateway, or private subnets when provided).
   - **ALB Security Group (`aws_security_group.alb`)**:
     - Ingress: TCP `80` from `var.allowed_cidr_blocks` (default `["0.0.0.0/0"]`).
     - Egress: TCP `var.app_port` to `aws_security_group.ecs.id` (or `0.0.0.0/0`).
   - **ECS Security Group (`aws_security_group.ecs`)**:
     - Ingress: TCP `var.app_port` **only** from `aws_security_group.alb.id`.
     - Egress: All outbound (`0.0.0.0/0`) for AWS SQS API calls, ECR image pulls, and CloudWatch Logs.
2. **Container Registry (`aws_ecr_repository`)**:
   - Always provision (or conditional on `var.create_ecr_repository`, default `true`) `aws_ecr_repository.app` with `scan_on_push = true` and `aws_ecr_lifecycle_policy` to retain recent images.
   - Effective container image: `var.container_image != "" ? var.container_image : "${aws_ecr_repository.app[0].repository_url}:${var.image_tag}"`.
3. **Logging (`aws_cloudwatch_log_group`)**:
   - Name: `/ecs/${local.name_prefix}` with configurable `log_retention_days` (default `14`).
4. **IAM Roles & Least-Privilege SQS Policy**:
   - `aws_iam_role.ecs_execution`: trusted by `ecs-tasks.amazonaws.com`, attaches `arn:aws:iam::aws:policy/service-role/AmazonECSTaskExecutionRolePolicy`.
   - `aws_iam_role.ecs_task`: trusted by `ecs-tasks.amazonaws.com`.
   - `aws_iam_role_policy.ecs_task_sqs`:
     - Statement 1 (queue-scoped): `sqs:CreateQueue`, `sqs:GetQueueAttributes`, `sqs:GetQueueUrl` on `var.sqs_queue_arn_pattern` (default `arn:aws:sqs:${var.aws_region}:${data.aws_caller_identity.current.account_id}:*`).
     - Statement 2 (account/region list): `sqs:ListQueues` on `"*"` (required by AWS IAM for `ListQueues`).
5. **Application Load Balancer**:
   - `aws_lb.this` (`internal = false`, `load_balancer_type = "application"`, attached to ALB SG and public subnets).
   - `aws_lb_target_group.this` (`port = var.app_port`, `protocol = "HTTP"`, `target_type = "ip"`, `health_check` with `path = "/health"`, `matcher = "200"`, `interval = 30`, `timeout = 5`, `healthy_threshold = 2`, `unhealthy_threshold = 3`).
   - `aws_lb_listener.http` (`port = 80`, `protocol = "HTTP"`, default `forward` action to `aws_lb_target_group.this.arn`).
6. **ECS Cluster, Task Definition & Fargate Service**:
   - `aws_ecs_cluster.this` (Container Insights enabled via `setting`).
   - `aws_ecs_task_definition.this` (`family = local.name_prefix`, `requires_compatibilities = ["FARGATE"]`, `network_mode = "awsvpc"`, `cpu = var.task_cpu`, `memory = var.task_memory`, `execution_role_arn`, `task_role_arn`):
     - Container `dyna-queue-manager`:
       - `portMappings`: `[{ containerPort = var.app_port, hostPort = var.app_port, protocol = "tcp" }]`
       - `environment`:
         - `BIND_ADDR = "0.0.0.0"`
         - `PORT = tostring(var.app_port)`
         - `AWS_REGION = var.aws_region`
         - Conditional `AWS_ENDPOINT_URL = var.aws_endpoint_url` (omitted when `var.aws_endpoint_url == ""`)
       - `logConfiguration`: `awslogs` driver writing to `aws_cloudwatch_log_group.this.name`.
   - `aws_ecs_service.this` (`launch_type = "FARGATE"`, `desired_count = var.desired_count`, `network_configuration`, `load_balancer` targeting `dyna-queue-manager` on `var.app_port`, `depends_on = [aws_lb_listener.http]`).

### 3.2 Module Outputs (`infra/modules/aws/outputs.tf`)

- `alb_dns_name`, `service_url` (`"http://${aws_lb.this.dns_name}"`), `ecr_repository_url`, `ecs_cluster_name`, `ecs_service_name`, `task_role_arn`, `execution_role_arn`, `log_group_name`.

---

## 4. Google Cloud Deployment HCL (`infra/modules/gcp/`) (Phase 4)

### 4.1 Resources to Provision

1. **Artifact Registry (`google_artifact_registry_repository.app`)**:
   - `location = var.gcp_region`, `repository_id = local.name_prefix`, `format = "DOCKER"`.
   - Effective container image: `var.container_image != "" ? var.container_image : "${var.gcp_region}-docker.pkg.dev/${var.gcp_project_id}/${google_artifact_registry_repository.app.repository_id}/${var.project_name}:${var.image_tag}"`.
2. **Service Account & IAM**:
   - `google_service_account.run` (`account_id` normalized to GCP 6–30 char lowercase/hyphen limits).
   - Optional `google_secret_manager_secret_iam_member` bindings (`roles/secretmanager.secretAccessor`) created when `var.aws_access_key_secret_id` / `var.aws_secret_key_secret_id` are non-empty, granting the Cloud Run service account read access only to those secrets.
3. **Cloud Run v2 Service (`google_cloud_run_v2_service.app`)**:
   - `name = local.name_prefix`, `location = var.gcp_region`, `ingress = var.ingress` (default `"INGRESS_TRAFFIC_ALL"`).
   - `template`:
     - `service_account = google_service_account.run.email`
     - `scaling { min_instance_count = var.min_instances, max_instance_count = var.max_instances }`
     - `containers` (single container `dyna-queue-manager`):
       - `image = local.effective_image`
       - `ports { container_port = var.app_port }` *(Note: Cloud Run v2 automatically injects `PORT` matching `ports.container_port` and rejects duplicate `PORT` entries in `env`; `BIND_ADDR` is explicitly set in `env`.)*
       - `resources.limits` (`cpu = var.cpu`, `memory = var.memory`)
       - `env`:
         - `BIND_ADDR = "0.0.0.0"`
         - `AWS_REGION = var.aws_region`
         - Conditional `AWS_ENDPOINT_URL` when `var.aws_endpoint_url != ""`
         - Conditional `AWS_ACCESS_KEY_ID` and `AWS_SECRET_ACCESS_KEY` via `value_source.secret_key_ref` (`version = "latest"`) when Secret Manager secret IDs are provided.
       - `startup_probe` (`http_get { path = "/health", port = var.app_port }`)
       - `liveness_probe` (`http_get { path = "/health", port = var.app_port }`)
4. **Invoker IAM (`google_cloud_run_v2_service_iam_member`)**:
   - `unauthenticated`: `count = var.enable_unauthenticated ? 1 : 0`, `role = "roles/run.invoker"`, `member = "allUsers"`.
   - `invokers`: `for_each = toset(var.invoker_members)`, `role = "roles/run.invoker"`, `member = each.value` (for private/authenticated callers).
5. **AWS SQS Authentication Options (Documented in Module & Plan)**:
   - **Option A (Secret Manager — built into HCL)**: Store IAM user or temporary STS keys in Secret Manager and mount as `AWS_ACCESS_KEY_ID` / `AWS_SECRET_ACCESS_KEY`.
   - **Option B (Recommended for production — Keyless Workload Identity Federation)**: Configure an AWS IAM OIDC Identity Provider for `https://accounts.google.com` trusting `google_service_account.run.unique_id`, and use an entrypoint/credential helper (or `AWS_WEB_IDENTITY_TOKEN_FILE` + `AWS_ROLE_ARN`) to exchange GCP metadata identity tokens via `sts:AssumeRoleWithWebIdentity` for SQS access (`sqs:CreateQueue`, `sqs:ListQueues`, `sqs:GetQueueAttributes`, `sqs:GetQueueUrl`).

### 4.2 Module Outputs (`infra/modules/gcp/outputs.tf`)

- `service_url` (`google_cloud_run_v2_service.app.uri`), `service_name`, `service_account_email`, `artifact_registry_url`.

---

## 5. OpenTofu Native Tests & Validation Plan (Phase 5)

All `.tftest.hcl` suites use `command = plan` with OpenTofu `mock_provider "aws"` and `mock_provider "google"` (zero cloud credentials or remote state required).

### 5.1 Root Tests (`infra/tests/root.tftest.hcl`)

- **`default_aws_only`**: `enable_aws = true`, `enable_gcp = false` → asserts `length(module.aws) == 1` and `length(module.gcp) == 0`.
- **`gcp_only_toggle`**: `enable_aws = false`, `enable_gcp = true` with `gcp_project_id = "test-proj"` → asserts `length(module.aws) == 0` and `length(module.gcp) == 1`.
- **`dual_cloud_toggle`**: both `true` → asserts both modules instantiated and both `aws_service_url` / `gcp_service_url` outputs populated.
- **`invalid_app_port_rejected`**: `app_port = 0` and `app_port = 70000` with `expect_failures = [var.app_port]`.
- **`invalid_environment_rejected`**: invalid `environment` string with `expect_failures = [var.environment]`.

### 5.2 AWS Module Tests (`infra/modules/aws/tests/aws.tftest.hcl`)

- Uses `mock_provider "aws"` with `override_data` / mock values for `data.aws_caller_identity.current` (`account_id = "123456789012"`).
- **`ecs_task_env_and_port`**: asserts decoded `jsondecode(aws_ecs_task_definition.this.container_definitions)[0]` contains `BIND_ADDR = "0.0.0.0"`, `PORT = "3000"` (or custom `app_port`), `AWS_REGION = "us-east-1"`, and `portMappings[0].containerPort == var.app_port`.
- **`optional_aws_endpoint_url`**: when `aws_endpoint_url = "https://sqs.local:9297"`, asserts `AWS_ENDPOINT_URL` is present in `environment`; when `""`, asserts it is omitted.
- **`alb_health_check_and_sg`**: asserts `aws_lb_target_group.this.health_check[0].path == "/health"`, `matcher == "200"`, `aws_lb_listener.http.port == 80`, and `aws_security_group.ecs` ingress rule allows `var.app_port`.
- **`iam_sqs_least_privilege`**: asserts `jsondecode(aws_iam_role_policy.ecs_task_sqs.policy)` contains `sqs:CreateQueue`, `sqs:ListQueues`, `sqs:GetQueueAttributes`, and `sqs:GetQueueUrl`.
- **`custom_image_and_outputs`**: verifies `container_image` override vs ECR URL fallback and non-empty outputs.

### 5.3 GCP Module Tests (`infra/modules/gcp/tests/gcp.tftest.hcl`)

- Uses `mock_provider "google"`.
- **`cloud_run_container_and_health_probes`**: asserts `google_cloud_run_v2_service.app.template[0].containers[0].ports[0].container_port == var.app_port`, `BIND_ADDR = "0.0.0.0"` in `env`, `AWS_REGION`, and both `startup_probe[0].http_get[0].path == "/health"` and `liveness_probe[0].http_get[0].path == "/health"`.
- **`artifact_registry_and_service_account`**: asserts `google_artifact_registry_repository.app.format == "DOCKER"` and `google_cloud_run_v2_service.app.template[0].service_account == google_service_account.run.email`.
- **`unauthenticated_iam_toggle`**: asserts `length(google_cloud_run_v2_service_iam_member.unauthenticated) == 1` with `member == "allUsers"` when `enable_unauthenticated = true`, and `0` when `false`.
- **`optional_endpoint_and_secret_refs`**: asserts `AWS_ENDPOINT_URL` env var and Secret Manager `secret_key_ref` + IAM `secretAccessor` bindings when secret IDs are set.

### 5.4 Verification Commands (Run After Phase 2–5 Implementation)

```sh
# 1. Formatting check across all HCL
tofu fmt -check -recursive infra/

# 2. Root module init, validate, and native tests
tofu -chdir=infra init -backend=false
tofu -chdir=infra validate
tofu -chdir=infra test

# 3. AWS module standalone init, validate, and native tests
tofu -chdir=infra/modules/aws init -backend=false
tofu -chdir=infra/modules/aws validate
tofu -chdir=infra/modules/aws test

# 4. GCP module standalone init, validate, and native tests
tofu -chdir=infra/modules/gcp init -backend=false
tofu -chdir=infra/modules/gcp validate
tofu -chdir=infra/modules/gcp test
```

---

## 6. Execution Sequence Across Subsequent Phases

1. **Phase 2**: Create `Dockerfile`, `.gitignore` Terraform additions, and `infra/` skeleton (`versions.tf`, `variables.tf`, `main.tf`, `outputs.tf`, `terraform.tfvars.example`, empty/stub module interfaces).
2. **Phase 3**: Implement `infra/modules/aws/` resources and wire into `infra/main.tf` & `infra/outputs.tf`.
3. **Phase 4**: Implement `infra/modules/gcp/` resources and wire into `infra/main.tf` & `infra/outputs.tf`.
4. **Phase 5**: Implement `infra/tests/root.tftest.hcl`, `infra/modules/aws/tests/aws.tftest.hcl`, and `infra/modules/gcp/tests/gcp.tftest.hcl`; run `tofu fmt`, `tofu validate`, and `tofu test` across root, AWS, and GCP modules until all pass.
