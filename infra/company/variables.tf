variable "cloudflare_api_token" {
  description = "Cloudflare API token with Zone:Edit, DNS:Edit, Zone Settings:Edit and Workers R2 Storage:Edit (My Profile › API Tokens)."
  type        = string
  sensitive   = true
}

variable "cloudflare_account_id" {
  description = "Cloudflare account id (dashboard › any domain › Overview, right-hand column, or the URL after dash.cloudflare.com/)."
  type        = string
}

variable "domain" {
  description = "The company domain."
  type        = string
  default     = "zcenery.nl"
}

variable "create_zone" {
  description = "true: Terraform adds the domain to Cloudflare. false: the domain is already on Cloudflare (for example bought at Cloudflare Registrar), Terraform only looks it up."
  type        = bool
  default     = false
}

# ── Website and tools (all on the cluster) ───────────────────────────────────

variable "site_ip" {
  description = "IPv4 of the website: the server_ip output of infra/terraform. Empty: no website records yet."
  type        = string
  default     = ""
}

variable "site_hosts" {
  description = "Names on the cluster (website and tools) that point at site_ip. \"demo\" = demo.zcenery.nl, \"@\" = zcenery.nl. Add a tool by adding its name, e.g. \"status\" or \"tools\"; on announcement day add \"@\" and \"www\"."
  type        = list(string)
  default     = ["demo"]
}

# ── Email ────────────────────────────────────────────────────────────────────

variable "mail_provider" {
  description = "Who hosts the mailboxes: migadu, zoho (EU data centre) or none."
  type        = string
  default     = "migadu"
  validation {
    condition     = contains(["migadu", "zoho", "none"], var.mail_provider)
    error_message = "mail_provider must be migadu, zoho or none."
  }
}

variable "mail_verify_txt" {
  description = "The ownership TXT value the mail provider shows when you add the domain, e.g. hosted-email-verify=abc123 (Migadu) or zoho-verification=zb123.zmverify.zoho.eu (Zoho)."
  type        = string
  default     = ""
}

variable "zoho_dkim_selector" {
  description = "Zoho only: the DKIM selector you chose in Zoho (Domains › Email configuration › DKIM), e.g. zmail."
  type        = string
  default     = "zmail"
}

variable "zoho_dkim_value" {
  description = "Zoho only: the DKIM TXT value Zoho shows (starts with v=DKIM1; k=rsa; p=...). Empty: no DKIM record yet."
  type        = string
  default     = ""
}

variable "extra_spf" {
  description = "Other services that send mail as @domain, as SPF mechanisms, e.g. [\"include:spf.brevo.com\"] once the website sends mail."
  type        = list(string)
  default     = []
}

variable "dmarc_policy" {
  description = "What receivers do with mail that fails SPF and DKIM: none (only report), quarantine (spam folder) or reject. Start with quarantine; reject once reports are clean."
  type        = string
  default     = "quarantine"
}

variable "report_email" {
  description = "Mailbox for DMARC and certificate (CAA) reports. Empty: dmarc@<domain>."
  type        = string
  default     = ""
}

# ── Storage ──────────────────────────────────────────────────────────────────

variable "r2_location" {
  description = "Where the R2 buckets live: weur (Western Europe), eeur, enam, wnam, apac, oc."
  type        = string
  default     = "weur"
}
