# Email for @zcenery.nl, hosted by Migadu or Zoho (EU). The mailboxes and aliases
# (info@ is the main address; support@, privacy@, press@, safety@, abuse@, dmarc@) are made in the provider's admin page;
# this file only publishes the DNS records that make mail arrive and not land in spam.

locals {
  mail = {
    migadu = {
      mx  = { "aspmx1.migadu.com" = 10, "aspmx2.migadu.com" = 20 }
      spf = "include:spf.migadu.com"
      dkim_cname = {
        for k in ["key1", "key2", "key3"] :
        "${k}._domainkey.${var.domain}" => "${k}.${var.domain}._domainkey.migadu.com"
      }
      cname = { "autoconfig.${var.domain}" = "autoconfig.migadu.com" }
      srv = {
        "_autodiscover._tcp" = { port = 443, target = "autodiscover.migadu.com" }
        "_submissions._tcp"  = { port = 465, target = "smtp.migadu.com" }
        "_imaps._tcp"        = { port = 993, target = "imap.migadu.com" }
      }
    }
    zoho = {
      mx         = { "mx.zoho.eu" = 10, "mx2.zoho.eu" = 20, "mx3.zoho.eu" = 50 }
      spf        = "include:zohomail.eu"
      dkim_cname = {}
      cname      = {}
      srv        = {}
    }
    none = { mx = {}, spf = "", dkim_cname = {}, cname = {}, srv = {} }
  }
  m = local.mail[var.mail_provider]

  spf_parts = compact(concat([local.m.spf], var.extra_spf))
  # No sender at all: say so, which stops others from sending as @domain.
  spf = length(local.spf_parts) == 0 ? "v=spf1 -all" : "v=spf1 ${join(" ", local.spf_parts)} -all"
}

resource "cloudflare_dns_record" "mx" {
  for_each = local.m.mx
  zone_id  = local.zone_id
  name     = var.domain
  type     = "MX"
  content  = each.key
  priority = each.value
  ttl      = 3600
  comment  = "Mail (${var.mail_provider})"
}

resource "cloudflare_dns_record" "mail_verify" {
  count   = var.mail_verify_txt == "" ? 0 : 1
  zone_id = local.zone_id
  name    = var.domain
  type    = "TXT"
  content = "\"${var.mail_verify_txt}\""
  ttl     = 3600
  comment = "Mail provider: domain ownership"
}

resource "cloudflare_dns_record" "spf" {
  zone_id = local.zone_id
  name    = var.domain
  type    = "TXT"
  content = "\"${local.spf}\""
  ttl     = 3600
  comment = "SPF: who may send as @${var.domain}"
}

resource "cloudflare_dns_record" "dkim_cname" {
  for_each = local.m.dkim_cname
  zone_id  = local.zone_id
  name     = each.key
  type     = "CNAME"
  content  = each.value
  ttl      = 3600
  proxied  = false
  comment  = "DKIM (${var.mail_provider})"
}

resource "cloudflare_dns_record" "dkim_txt" {
  count   = var.mail_provider == "zoho" && var.zoho_dkim_value != "" ? 1 : 0
  zone_id = local.zone_id
  name    = "${var.zoho_dkim_selector}._domainkey.${var.domain}"
  type    = "TXT"
  content = "\"${var.zoho_dkim_value}\""
  ttl     = 3600
  comment = "DKIM (zoho)"
}

resource "cloudflare_dns_record" "dmarc" {
  zone_id = local.zone_id
  name    = "_dmarc.${var.domain}"
  type    = "TXT"
  content = "\"v=DMARC1; p=${var.dmarc_policy}; rua=mailto:${local.report_email}; adkim=s; aspf=s\""
  ttl     = 3600
  comment = "DMARC: what to do with fake @${var.domain} mail"
}

# Mail apps (Thunderbird, Apple Mail, Outlook) find the server settings by themselves.
resource "cloudflare_dns_record" "mail_cname" {
  for_each = local.m.cname
  zone_id  = local.zone_id
  name     = each.key
  type     = "CNAME"
  content  = each.value
  ttl      = 3600
  proxied  = false
  comment  = "Mail app setup (${var.mail_provider})"
}

resource "cloudflare_dns_record" "mail_srv" {
  for_each = local.m.srv
  zone_id  = local.zone_id
  name     = "${each.key}.${var.domain}"
  type     = "SRV"
  ttl      = 3600
  data     = { priority = 0, weight = 1, port = each.value.port, target = each.value.target }
  comment  = "Mail app setup (${var.mail_provider})"
}
