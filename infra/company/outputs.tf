output "name_servers" {
  description = "Set these at your registrar if the domain is not at Cloudflare Registrar."
  value       = local.name_servers
}

output "dnssec_ds" {
  description = "DS record for the registrar (only needed outside Cloudflare Registrar)."
  value       = cloudflare_zone_dnssec.main.ds
}

output "website" {
  value = [for h, f in local.fqdn : "https://${f}/" if var.site_ip != ""]
}

output "spf" {
  value = local.spf
}

output "r2_endpoint" {
  description = "S3 endpoint for the buckets (R2_ENDPOINT in infra/backup.sh)."
  value       = "https://${var.cloudflare_account_id}.r2.cloudflarestorage.com"
}
