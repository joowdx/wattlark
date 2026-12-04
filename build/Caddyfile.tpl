# The web server child of `wattlark:serve` (research.md R2, R11): FrankenPHP in classic mode (no
# workers), started as `wattlark run --config <rendered copy> --adapter caddyfile`. The command
# fills the placeholders and writes the copy to <data dir>/storage/framework/Caddyfile:
#   {{port}}  the port (loopback and WATTLARK_BIND share it)
#   {{bind}}  127.0.0.1 until an owner exists; then the WATTLARK_BIND host, beside 127.0.0.1
#             unless it is a wildcard
#   {{root}}  the app's public directory
# Nothing here reaches the network: no admin endpoint, no certificates, no ACME. No `encode`:
# compression would buffer the live stream (the R2 spike ran php-server with --no-compress).
{
	admin off
	auto_https off
	persist_config off
	skip_install_trust
	grace_period 2s

	frankenphp {
		num_threads 16
		max_wait_time 5s
	}
}

http://:{{port}} {
	bind {{bind}}
	# Vite's hashed files never change under a name (compat §11).
	@assets path /build/assets/*
	header @assets Cache-Control "public, max-age=31536000, immutable"
	header @assets X-Content-Type-Options nosniff
	php_server {
		root {{root}}
	}
}
