# Mailing

Self-hosted newsletter and mailing list manager. White-labeled commercial build based on [listmonk](https://github.com/knadh/listmonk).

Customer-facing admin and public surfaces use the **Mailing** brand (Cursor Light UI, no upstream logos, docs links, or update phone-home).

## Languages

| Area | Language |
| --- | --- |
| Backend | **Go** |
| Campaign hot-path worker | **Rust** |
| Admin UI | **JavaScript**, **HTML**, **CSS** |
| Email builder | **TypeScript** |
| Tooling | Python, Makefile, Shell, Dockerfile |

Primary stack: **Go** + PostgreSQL. Admin UI is server-rendered (HTML templates + Alpine.js), built with **Bun**. High-volume campaign MIME build and SMTP can be offloaded to the optional **Rust** `mailing-worker`.

## Requirements

- Go 1.22+
- Bun (admin frontend)
- PostgreSQL 13+
- Python 3 (icon sprite build)
- Rust / Cargo (optional, for `mailing-worker`)

## Build

```shell
git clone https://github.com/msandroid/mailing.git
cd mailing
make dist
```

This builds the admin frontend and embeds static assets into a single `listmonk` binary (runtime binary name kept for upstream compatibility).

## Run

```shell
cp config.toml.sample config.toml   # set DB credentials
./listmonk --install --yes
./listmonk
```

Open `http://localhost:9000/admin`.

### Docker

```shell
docker compose up -d
```

## Rust campaign worker (optional)

Offloads campaign **MIME assembly + SMTP** (and optional **minijinja** personalization) to a separate process. Go keeps admin UI, API, and campaign orchestration. Protocol: length-prefixed JSON — see [`crates/mailing-worker/PROTOCOL.md`](crates/mailing-worker/PROTOCOL.md).

```shell
# Build + run worker
make build-rust-worker
./target/release/mailing-worker --listen 127.0.0.1:9070

# Enable in config.toml
# [app.rust_worker]
# enabled = true
# address = "127.0.0.1:9070"
# dry_run = false
```

With `enabled = true`, running campaigns that use the `email` messenger send pre-rendered bodies through the worker. Set `dry_run = true` to exercise MIME build without SMTP.

```shell
make test-rust-worker
```

## White-label

- Product name: **Mailing**
- Admin theme: Cursor Light (light-locked)
- Default site name: Mailing
- Public/email “powered by” footers removed
- Upstream update checks disabled
- Admin docs links to listmonk.app removed

Email protocol headers such as `X-Listmonk-*` are kept for bounce-provider compatibility.

## License

AGPL v3 (same as upstream). If you sell or host this commercially, you must comply with AGPL (including offering corresponding source to users who interact with the networked service).

## Upstream

Forked from [knadh/listmonk](https://github.com/knadh/listmonk).
