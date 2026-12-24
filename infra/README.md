# The website demo on Kubernetes (D167)

The website and its server (`apps/server/`) on a small Kubernetes cluster, built with Terraform.
It's **public** since 20 Dec 2026: no login, and search engines may index it.

```
             https://zcenery.nl  (empty domain: <ip>.sslip.io)
                        │
   Hetzner Cloud, nbg1  ▼
  ┌──────────────────────────────┐   private network 10.0.1.0/24   ┌──────────────────────┐
  │ zcenery-demo-server (cx23)   │◄───────────────────────────────►│ zcenery-demo-agent   │
  │ k3s control plane + pods     │                                 │ k3s worker (cx23)    │
  │ Traefik :80/:443, TLS by LE  │                                 │                      │
  │ primary IP (kept on rebuild) │                                 │                      │
  └──────────────────────────────┘                                 └──────────────────────┘
  namespace zcenery: Deployment site (ghcr.io/ta100rik/zcenery-site:main) + 2 GB library volume
```

## What it costs

| Part | Per month (excl. VAT) |
|---|---|
| 2 × CX23 (2 vCPU, 4 GB, 40 GB disk, 20 TB traffic), each with its IPv4 | about €12 |
| Load balancer | €0: Traefik in k3s takes 80/443 on the node itself |
| Kubernetes control plane | €0: k3s runs on the first node |
| Image registry (ghcr.io, private) | €0 within GitHub's free storage |
| **Total** | **about €12, about €14.50 with 21 % VAT**, so within €20 |

Hetzner bills by the hour, with each server capped at its monthly price; `infra/down.sh` stops all
costs. Prices went up in 2026, so check the current price on Hetzner's site. If a CX23 can't be
ordered in your location, set `server_type = "cx33"` or `"cpx22"` (these cost more), or `location = "fsn1"`.

## Once: what you need

1. A Hetzner Cloud account and project. Make an API token (Security › API tokens, Read & Write).
2. On your computer: `terraform` (1.6+), `kubectl`, `ssh`, `openssl` (`brew install terraform kubectl` on a Mac).
3. `cp infra/terraform/terraform.tfvars.example infra/terraform/terraform.tfvars` and fill in
   the token and your SSH public key. Best also `admin_cidrs = ["<your ip>/32"]`.
4. A GitHub token (classic) with `read:packages`, so the cluster can pull the private image.
5. Docker or Podman on your computer, and once `echo <GitHub token with write:packages> | docker login ghcr.io -u ta100rik --password-stdin` (`podman login` the same way).
   Then `make image` builds the website image here and pushes `ghcr.io/ta100rik/zcenery-site:main` (no GitHub Actions needed).
   **No Docker here (e.g. Windows without virtualization)?** Skip steps 4–5 and run `BUILD_ON_SERVER=1 bash infra/up.sh`:
   it builds the image on the first server from your committed code and runs the site there, without ghcr.io.
   **Built here but no token on the servers?** `bash infra/image.sh` (or only its build), then `SEND_IMAGE=1 bash infra/up.sh`:
   the image goes to the first server over SSH.

## Build it

```bash
export GHCR_USER=<github name> GHCR_TOKEN=<token with read:packages>   # only needed the first time
make demo            # = bash infra/up.sh
```

It builds the servers, waits for k3s, fetches `infra/kubeconfig`, puts the site on, and prints
the address. The first run takes about 5 minutes.

Reported library files wait for an admin: put your library account name in `ADMINS` in `k8s/configmap.yaml`.

**Update the live site:** `make deploy` (on Windows: `bash infra/deploy.sh` in Git Bash). It builds the committed code with
Docker or Podman, sends the image to the server over SSH, restarts the site and checks that it answers. No GitHub token needed.

**Try it first on the test copy:** `make deploy-test` (Windows: `bash infra/deploy-test.sh`) puts your code on
`https://test.<host>/`, with its own empty library and hidden from search engines; the live site isn't touched.
The test copy runs on the same servers, so it costs nothing extra. Remove it with `kubectl delete namespace zcenery-test`.

Or by hand: `make image && make demo` after a change to the site: it changes only what differs and restarts the site.

| | |
|---|---|
| `export KUBECONFIG=infra/kubeconfig` | then `kubectl -n zcenery get pods`, `logs deploy/site` |
| `bash infra/backup.sh` | the library (accounts, shared files) into `infra/backups/` |
| `bash infra/ingress.sh` | web addresses only: after changing `domain`, points the site at it and redirects www + the old sslip address |
| `bash infra/r2-secret.sh` | nightly library backup to R2 (02:30 UTC): keys from `~/.zcenery-r2.env` into the cluster, then one test run |
| `bash infra/orders-secret.sh` | ordering on the test copy (`ORDERS=on` only in k8s-test): Mollie test key from `~/.zcenery-orders.env` into secret `orders`, then a restart. Orders are files in the library volume (`/data/library/orders`), so the nightly backup has them |
| `bash infra/mail-secret.sh` | the mailbox the site sends from (`SMTP_USER`, `SMTP_PASS`) from `~/.zcenery-mail.env` into secret `mail`, then a restart. The site then mails info@ when a library file is first reported and when it gets hidden; without it nothing is sent |
| `bash infra/sso-secret.sh` | turns on Continue with Google: client ID and secret from `~/.zcenery-sso.env` into secret `sso`, then a restart. Without it accounts use a name and a password. Someone locked out of their Google account: `apps/server/src/unlock.ts` |
| `make demo-down` (= `infra/down.sh`) | backs up, then removes everything from Hetzner |
| Your own domain | `domain = "demo.zcenery.nl"` in tfvars; the DNS record, email and off-server backups are in [`company/`](company/README.md) (`make company`) |

## Files

| | |
|---|---|
| `terraform/` | Hetzner: network, firewall (22 and 6443 only from `admin_cidrs`), primary IP, two servers; cloud-init installs k3s and sets up Traefik with Let's Encrypt |
| `k8s/` | namespace, Deployment (non-root, read-only filesystem), Service, library volume, Traefik routes and middlewares (security headers, HTTP→HTTPS) |
| `up.sh` · `backup.sh` · `down.sh` | build/update · back up · tear down |
| `image.sh` (`make image`) | builds the website image on your computer (amd64) and pushes it to ghcr.io |

## Security updates

`up.sh` turns on Ubuntu's automatic security updates on both servers. When an update needs a
reboot, the worker restarts at 04:00 UTC and the server at 04:30 UTC, so the site is offline for a minute or two.

## A demo, not production (yet)

- One copy of the site (the library is files on one volume, which can only have one writer); the
  volume is on one node's disk (`local-path`), so `backup.sh` before rebuilding servers.
- The Terraform state stays on your computer (`infra/terraform/terraform.tfstate`, git-ignored) and holds the k3s token.
- The k3s token is also in the servers' cloud-init data; anyone with the Hetzner project can read it.
- Later: deploy from a pipeline on your own build machine, remote Terraform state,
  Hetzner volumes (CSI) for the library, and a staging/production split.
