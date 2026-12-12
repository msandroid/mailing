# mailing

Self-hosted newsletter and mailing list manager. Based on [listmonk](https://github.com/knadh/listmonk), with a Cursor Black admin theme and local auth bypass for open admin access.

## Languages

| Area | Language |
| --- | --- |
| Backend | **Go** |
| Admin UI | **JavaScript**, **HTML**, **CSS** |
| Email builder | **TypeScript** |
| Tooling | Python, Makefile, Shell, Dockerfile |

Primary stack: **Go** + PostgreSQL. Admin UI is server-rendered (HTML templates + Alpine.js), built with **Bun**.

## Requirements

- Go 1.22+
- Bun (admin frontend)
- PostgreSQL 13+
- Python 3 (icon sprite build)

## Build

```shell
git clone https://github.com/msandroid/mailing.git
cd mailing
make dist
```

This builds the admin frontend and embeds static assets into a single `listmonk` binary.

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

## Upstream

Upstream project: [knadh/listmonk](https://github.com/knadh/listmonk) — [docs](https://listmonk.app/docs) · [demo](https://demo.listmonk.app)

## License

AGPL v3 (same as listmonk).
