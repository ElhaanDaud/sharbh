# Sharbh Workspace Deployment Bundle (`deploy/`)

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-21
* **Version:** `0.0.1`
* **Status:** Active
* **Standard:** ASD-STE100 Issue 9

This folder holds portable deployment files for `app.sharbh.dev` (`srx-web` + `srxd` + `cloudflared`). All files avoid shell scripts and store zero secrets.

## Security Model

* Keep `srx-web` bound to `127.0.0.1:4175` with zero open public firewall ports.
* Place Cloudflare Access (Zero Trust) in front of `app.sharbh.dev` for browser authentication.
* Pass the Cloudflare Tunnel connector token through an environment file or secret store at runtime.

## Option 1: Local Mac or Linux Host (`$0/mo`)

1. Install `cloudflared`:
   * macOS: `brew install cloudflared`
   * Linux: install from the official Cloudflare package repository.
2. Save the remotely managed tunnel token in `~/.config/sharbh/cloudflared-token` with mode `0600`.
3. Start `srxd` and `srx web serve --bind 127.0.0.1:4175 --state-dir <STATE_DIR> --workspace <REPO_DIR>`.
4. Start the connector:
   ```text
   cloudflared tunnel --no-autoupdate run --token-file ~/.config/sharbh/cloudflared-token
   ```

## Option 2: Always-On Linux VM (`systemd`, Oracle Free ARM `$0/mo` or Hetzner)

1. Copy `srxd` and `srx` to `/usr/local/bin/`.
2. Create system user `srx` with state dir `/var/lib/sharbh` and workspace dir `/srv/sharbh/workspace`.
3. Store `TUNNEL_TOKEN=<token>` in `/etc/sharbh/cloudflared.env` with mode `0600`.
4. Copy `deploy/systemd/*.service` to `/etc/systemd/system/`.
5. Run:
   ```text
   systemctl daemon-reload
   systemctl enable --now srxd srx-web cloudflared
   ```

## Option 3: Container Stack (`Containerfile` + `compose.yaml`)

1. Export `CLOUDFLARE_TUNNEL_TOKEN` from your secret manager.
2. Launch all three services with zero exposed host ports:
   ```text
   docker compose -f deploy/compose.yaml up -d --build
   ```

`cloudflared` shares the `srx-web` network namespace (`network_mode: "service:srx-web"`), so `http://127.0.0.1:4175` stays private.

## Option 4: Fly.io Auto-Stop Machine (`fly.toml`)

1. Create the Fly app and attach a persistent volume named `sharbh_state` at `/var/lib/sharbh`.
2. Deploy with `fly deploy -c deploy/fly.toml --dockerfile deploy/Containerfile`.
3. Keep `auto_stop_machines = "stop"` and `min_machines_running = 0` so idle cost stays minimal.
