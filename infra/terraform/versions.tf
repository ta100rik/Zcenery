terraform {
  required_version = ">= 1.6"
  required_providers {
    hcloud = {
      source  = "hetznercloud/hcloud"
      version = "~> 1.70"
    }
    random = {
      source  = "hashicorp/random"
      version = "~> 3.6"
    }
  }
  # State is kept on this computer (infra/terraform/terraform.tfstate, git-ignored).
  # It holds the k3s token: keep it safe, and move it to a remote backend once more people deploy.
}

provider "hcloud" {
  token = var.hcloud_token
}
