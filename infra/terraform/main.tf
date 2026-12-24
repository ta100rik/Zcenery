# The Zcenery demo: two small Hetzner servers running k3s, with no paid load balancer.
#   server: k3s control plane, also runs pods, owns the public IP the website is on
#   agent:  a second worker node
# Traefik (part of k3s) takes ports 80/443 on the nodes and gets Let's Encrypt certificates.

resource "random_password" "k3s_token" {
  length  = 48
  special = false
}

resource "hcloud_ssh_key" "admin" {
  name       = "${var.name}-admin"
  public_key = var.ssh_public_key
}

resource "hcloud_network" "net" {
  name     = "${var.name}-net"
  ip_range = "10.0.0.0/16"
}

resource "hcloud_network_subnet" "nodes" {
  network_id   = hcloud_network.net.id
  type         = "cloud"
  network_zone = "eu-central"
  ip_range     = "10.0.1.0/24"
}

resource "hcloud_firewall" "nodes" {
  name = "${var.name}-fw"

  rule {
    description = "SSH"
    direction   = "in"
    protocol    = "tcp"
    port        = "22"
    source_ips  = var.admin_cidrs
  }
  rule {
    description = "Kubernetes API"
    direction   = "in"
    protocol    = "tcp"
    port        = "6443"
    source_ips  = var.admin_cidrs
  }
  rule {
    description = "HTTP (Let's Encrypt, redirect to HTTPS)"
    direction   = "in"
    protocol    = "tcp"
    port        = "80"
    source_ips  = ["0.0.0.0/0", "::/0"]
  }
  rule {
    description = "HTTPS"
    direction   = "in"
    protocol    = "tcp"
    port        = "443"
    source_ips  = ["0.0.0.0/0", "::/0"]
  }
  rule {
    description = "ICMP"
    direction   = "in"
    protocol    = "icmp"
    source_ips  = ["0.0.0.0/0", "::/0"]
  }
  # Traffic between the nodes goes over the private network, which the firewall doesn't filter.
}

# A primary IP that outlives the server, so DNS keeps pointing at it after a rebuild.
resource "hcloud_primary_ip" "web" {
  name        = "${var.name}-web"
  type        = "ipv4"
  location    = var.location
  auto_delete = false
}

locals {
  server_private_ip = "10.0.1.10"
  agent_private_ip  = "10.0.1.11"
  host              = var.domain != "" ? var.domain : "${hcloud_primary_ip.web.ip_address}.sslip.io"
}

resource "hcloud_server" "server" {
  name         = "${var.name}-server"
  server_type  = var.server_type
  image        = var.image
  location     = var.location
  ssh_keys     = [hcloud_ssh_key.admin.id]
  firewall_ids = [hcloud_firewall.nodes.id]
  labels       = { app = "zcenery", role = "server" }

  public_net {
    ipv4_enabled = true
    ipv4         = hcloud_primary_ip.web.id
    ipv6_enabled = true
  }

  network {
    network_id = hcloud_network.net.id
    ip         = local.server_private_ip
  }

  user_data = templatefile("${path.module}/cloud-init/server.yaml.tftpl", {
    token      = random_password.k3s_token.result
    channel    = var.k3s_channel
    private_ip = local.server_private_ip
    public_ip  = hcloud_primary_ip.web.ip_address
    acme_email = var.acme_email
  })

  depends_on = [hcloud_network_subnet.nodes]

  lifecycle {
    ignore_changes = [user_data, image]
  }
}

resource "hcloud_server" "agent" {
  name         = "${var.name}-agent"
  server_type  = var.server_type
  image        = var.image
  location     = var.location
  ssh_keys     = [hcloud_ssh_key.admin.id]
  firewall_ids = [hcloud_firewall.nodes.id]
  labels       = { app = "zcenery", role = "agent" }

  public_net {
    ipv4_enabled = true # needed to pull images (ghcr.io has no IPv6)
    ipv6_enabled = true
  }

  network {
    network_id = hcloud_network.net.id
    ip         = local.agent_private_ip
  }

  user_data = templatefile("${path.module}/cloud-init/agent.yaml.tftpl", {
    token      = random_password.k3s_token.result
    channel    = var.k3s_channel
    private_ip = local.agent_private_ip
    server_ip  = local.server_private_ip
  })

  depends_on = [hcloud_network_subnet.nodes, hcloud_server.server]

  lifecycle {
    ignore_changes = [user_data, image]
  }
}
