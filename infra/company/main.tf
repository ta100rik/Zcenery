# Company infrastructure that outlives the demo: the domain on Cloudflare (free DNS),
# website records, email records, and storage for backups and Terraform state (R2, free tier).
# This is separate from infra/terraform on purpose: `make demo-down` must never take mail down.

resource "cloudflare_zone" "main" {
  count   = var.create_zone ? 1 : 0
  account = { id = var.cloudflare_account_id }
  name    = var.domain
  type    = "full"
}

data "cloudflare_zone" "main" {
  count  = var.create_zone ? 0 : 1
  filter = { name = var.domain }
}

locals {
  zone_id      = var.create_zone ? cloudflare_zone.main[0].id : data.cloudflare_zone.main[0].zone_id
  name_servers = var.create_zone ? cloudflare_zone.main[0].name_servers : data.cloudflare_zone.main[0].name_servers
  report_email = var.report_email != "" ? var.report_email : "dmarc@${var.domain}"
  fqdn         = { for h in var.site_hosts : h => h == "@" ? var.domain : "${h}.${var.domain}" }
}

# DNSSEC: signs the zone so nobody can fake its answers. At Cloudflare Registrar it is switched on
# by itself; at another registrar paste the DS record (output dnssec_ds) there.
resource "cloudflare_zone_dnssec" "main" {
  zone_id = local.zone_id
  status  = "active"
}

# ── Website and tools ────────────────────────────────────────────────────────
# Every name in site_hosts points at the cluster; Traefik sends each name to its own app
# (an Ingress per app in infra/k8s). Not proxied: Traefik on the server gets its own Let's Encrypt certificate (HTTP-01).

resource "cloudflare_dns_record" "site" {
  for_each = var.site_ip == "" ? {} : local.fqdn
  zone_id  = local.zone_id
  name     = each.value
  type     = "A"
  content  = var.site_ip
  ttl      = 300
  proxied  = false
  comment  = "On the cluster (infra/terraform server_ip)"
}

# Only Let's Encrypt may issue certificates for the domain; others are refused and reported.
resource "cloudflare_dns_record" "caa" {
  for_each = {
    issue     = { tag = "issue", value = "letsencrypt.org" }
    issuewild = { tag = "issuewild", value = ";" }
    iodef     = { tag = "iodef", value = "mailto:${local.report_email}" }
  }
  zone_id = local.zone_id
  name    = var.domain
  type    = "CAA"
  ttl     = 3600
  data    = { flags = 0, tag = each.value.tag, value = each.value.value }
  comment = "Certificates: Let's Encrypt only"
}
