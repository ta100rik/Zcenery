# Cloudflare R2: S3-compatible storage. Free up to 10 GB a month and with no download fees,
# which is far more than the library backups and Terraform state need.
#   zcenery-backups  library backups from infra/backup.sh (copies off the server)
#   zcenery-tfstate  Terraform state, once more than one person deploys (see README)
# The access keys for these buckets are made by hand (R2 › Manage API tokens): Terraform would
# otherwise have to store the secret in its state.

resource "cloudflare_r2_bucket" "backups" {
  account_id = var.cloudflare_account_id
  name       = "zcenery-backups"
  location   = var.r2_location
}

resource "cloudflare_r2_bucket" "tfstate" {
  account_id = var.cloudflare_account_id
  name       = "zcenery-tfstate"
  location   = var.r2_location
}

# Backups older than 90 days are deleted, so the bucket stays inside the free 10 GB.
resource "cloudflare_r2_bucket_lifecycle" "backups" {
  account_id  = var.cloudflare_account_id
  bucket_name = cloudflare_r2_bucket.backups.name
  rules = [{
    id         = "expire-old-backups"
    enabled    = true
    conditions = { prefix = "" }
    delete_objects_transition = {
      condition = { type = "Age", max_age = 90 * 24 * 60 * 60 }
    }
  }]
}
