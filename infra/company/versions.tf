terraform {
  required_version = ">= 1.6"
  required_providers {
    cloudflare = {
      source  = "cloudflare/cloudflare"
      version = "~> 5.0"
    }
  }
  # State stays on this computer (infra/company/terraform.tfstate, git-ignored). It holds no
  # passwords, only names and ids, but keep it: without it Terraform no longer knows what it made.
}

provider "cloudflare" {
  api_token = var.cloudflare_api_token
}
