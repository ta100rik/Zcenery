variable "hcloud_token" {
  description = "Hetzner Cloud API token (read & write), from the Hetzner Console › project › Security › API tokens."
  type        = string
  sensitive   = true
}

variable "name" {
  description = "Prefix for every resource."
  type        = string
  default     = "zcenery-demo"
}

variable "location" {
  description = "Hetzner location: nbg1 or fsn1 (Germany), hel1 (Finland)."
  type        = string
  default     = "nbg1"
}

variable "server_type" {
  description = "Size of both nodes. cx23 (2 vCPU, 4 GB) is the cheapest x86 type; if it can't be ordered, try cx33 or cpx22 (check: hcloud server-type list)."
  type        = string
  default     = "cx23"
}

variable "image" {
  description = "OS image of the nodes."
  type        = string
  default     = "ubuntu-24.04"
}

variable "k3s_channel" {
  description = "k3s release channel (stable, latest) or a version like v1.33.5+k3s1."
  type        = string
  default     = "stable"
}

variable "ssh_public_key" {
  description = "Your SSH public key (the contents of ~/.ssh/id_ed25519.pub): the only way onto the nodes."
  type        = string
}

variable "admin_cidrs" {
  description = "Addresses allowed to SSH and to reach the Kubernetes API (6443). Your own IP as x.x.x.x/32; the default lets everyone try (keys and the k3s token still protect it)."
  type        = list(string)
  default     = ["0.0.0.0/0", "::/0"]
}

variable "domain" {
  description = "Host name of the website, e.g. zcenery.nl (live since 20 Dec) (point its A record at the output server_ip). Empty: <ip>.sslip.io, which works without DNS."
  type        = string
  default     = ""
}

variable "acme_email" {
  description = "Optional e-mail for Let's Encrypt."
  type        = string
  default     = ""
}
