output "server_ip" {
  description = "Public IP of the website (point your domain's A record here)."
  value       = hcloud_primary_ip.web.ip_address
}

output "agent_ip" {
  value = hcloud_server.agent.ipv4_address
}

output "host" {
  description = "Host name the website is served on."
  value       = local.host
}

output "url" {
  value = "https://${local.host}/"
}

output "ssh" {
  value = "ssh root@${hcloud_primary_ip.web.ip_address}"
}
