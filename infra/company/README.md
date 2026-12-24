# Company infrastructure (D168)

What Zcenery needs as a company next to the website: the **zcenery.nl** domain, DNS for the
website and tools, **email** (info@, support@, privacy@, press@, safety@), and **backups off the
server**. Built with Terraform on Cloudflare, and kept apart from the demo (`infra/terraform`)
so that `make demo-down` never takes the domain or email down.

```
 registrar ──► Cloudflare DNS (zcenery.nl, DNSSEC) ──► demo / www / tools …  A ─► cluster (infra/terraform)
                     │                                  MX, SPF, DKIM, DMARC ─► Migadu (or Zoho EU) mailboxes
                     └─ R2 buckets: zcenery-backups (infra/backup.sh), zcenery-tfstate (later)
```

## What it costs

| Part | Price | Per month |
|---|---|---|
| Website demo (`infra/terraform`) | about €12 + VAT | about €14.50 |
| Domain zcenery.nl, bought at a registrar of Zyad's choice (Cloudflare Registrar has no .nl); DNS at Cloudflare | about €5–10 a year | under €1 |
| Email: Migadu Micro (unlimited mailboxes and aliases, 5 GB, 20 sent mails a day) | $19 a year | about €1.40 |
| Cloudflare DNS, DNSSEC, R2 up to 10 GB | free | €0 |
| Uptime check (UptimeRobot or Better Stack free plan) | free | €0 |
| **Total** | | **about €17, within €20** |

Email instead with **Zoho Mail Lite** (EU): $1 per person a month, aliases free. Migadu's Micro plan
sends at most 20 mails a day; if that gets tight, Mini is $9 a month. Check the providers' price pages:
these are December 2026 prices.

## Once: set it up

1. **Cloudflare account** (free). Buy `zcenery.nl` at any registrar, add it to Cloudflare and set the registrar's nameservers to Cloudflare's, or add a domain you
   already own (then set `create_zone = true` and put the printed `name_servers` at your registrar).
2. **API token**: My Profile › API Tokens › Create token, with *Zone:Edit, DNS:Edit, Zone
   Settings:Edit* and *Account › Workers R2 Storage:Edit*. Note the **account id** too.
3. **Email account**: sign up at Migadu (Micro plan) and add the domain. Copy its
   `hosted-email-verify=…` value.
4. `cp infra/company/terraform.tfvars.example infra/company/terraform.tfvars`, fill in the token,
   account id, `mail_verify_txt`, and `site_ip` (the `server_ip` from `make demo`).
5. `make company` (Terraform shows the plan first, type `yes`).
6. Back at Migadu: press *Verify DNS*, then make the mailboxes and aliases:
   one mailbox for you, and **hello, support, privacy, press, safety, abuse, dmarc** as aliases to it
   (these addresses are already on the website and in the legal pages).
7. In `infra/terraform/terraform.tfvars` set `domain = "demo.zcenery.nl"` and
   `acme_email = "info@zcenery.nl"`, then `make demo`, so the demo moves to its real name.

**Zoho instead:** `mail_provider = "zoho"`, sign up at zoho.eu, put its `zoho-verification=…` in
`mail_verify_txt`, `make company`, then turn on DKIM in Zoho and put the value in `zoho_dkim_value`
and run `make company` again. Compare the MX and SPF values with Zoho's Domain Setup page.

## Website and tools

Every name in `site_hosts` points at the cluster: `["demo"]` now; add `"tools"`, `"status"` or any
other name for a tool and run `make company`. Each name needs its own Ingress in `infra/k8s`
(the site's is `ingress.yaml`), and Traefik fetches its certificate. On announcement day add
`"@"` and `"www"`. Only Let's Encrypt may issue certificates for the domain (CAA records).

## Backups off the server

Make an R2 token (R2 › Manage API tokens › *Object Read & Write*, bucket `zcenery-backups`), then:

```bash
export R2_ENDPOINT=$(terraform -chdir=infra/company output -raw r2_endpoint)
export R2_ACCESS_KEY_ID=… R2_SECRET_ACCESS_KEY=…
bash infra/backup.sh     # local copy in infra/backups/ and one in R2; R2 keeps 90 days
```

## The rest, by hand (free)

| | |
|---|---|
| **Password manager** | Bitwarden (free) for every login below, with recovery codes in it |
| **Two-factor login** | on Cloudflare, Hetzner, GitHub and the mail provider: these four control everything |
| **Domain** | auto-renew on, and a card that doesn't expire; Cloudflare locks transfers by itself |
| **Uptime** | a free UptimeRobot or Better Stack check on `https://demo.zcenery.nl/`, alerting info@ |
| **DMARC reports** | arrive at dmarc@; when only Migadu shows up for a few weeks, set `dmarc_policy = "reject"` |

## Later

- **Website mail** (sign-up confirmations, the newsletter in the privacy policy): use a sending
  service such as Brevo or Postmark, not the mailboxes, and add it to `extra_spf`.
- **Terraform state in R2** (bucket `zcenery-tfstate`), once more than one person deploys.
- Pipelines that deploy, and the scrum board (GitHub Projects), as agreed in D167.
