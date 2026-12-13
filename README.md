<h1><img src="assets/title.svg" alt="embers"></h1>

A small alert daemon for a single server. It watches the host and your Docker containers, and when something crosses a threshold you set, an LLM looks into it and sends you a short report, so you get "postgres is eating all the RAM" and not just "memory: 93%".

Each alert fires once, then stays quiet until the metric goes back to normal and crosses the line again. If the LLM call fails, you still get the raw alert.

## Install

You need an API key for any OpenAI-compatible provider. The model has to support tool calling.

### Docker Compose

```sh
mkdir embers && cd embers
curl -O https://raw.githubusercontent.com/axshx/embers/rust/docker-compose.yml
curl -o config.toml https://raw.githubusercontent.com/axshx/embers/rust/config.example.toml
```

Fill in `config.toml`, then:

```sh
docker compose up -d
```

To update, `docker compose pull && docker compose up -d`.

### From source

Needs Rust 1.97.1+ and a C compiler.

```sh
git clone https://github.com/axshx/embers && cd embers
cp config.example.toml config.toml   # fill it in
cargo run
```

The kernel log tool needs root, the rest works without it if your user can use Docker.

## Config

An alert is a metric, a threshold, and a cooldown:

```toml
[[alerts]]
metric = "system.memory.used_pct"
above = 90
cooldown_secs = 1800
```

Use `below` for the other direction. There are metrics for memory, swap, CPU, disks, and each container's memory and CPU; `config.example.toml` lists them all.

Reports go to Discord, Slack or Telegram, as many as you want:

```toml
[[sinks]]
type = "discord"
url = "https://discord.com/api/webhooks/..."
```

With no sinks, reports only show up in `docker logs embers`.

## What the LLM can see

It has no shell, only four read-only tools: the kernel log, the busiest processes, the container list, and container logs.

What they return goes to your LLM provider, container logs included. If you don't want that leaving your server, point `base_url` at a local model.

The container gets `/` read-only and the Docker socket. The socket is basically root access, so read the code first if that bothers you.

## Not done yet

- a ping when an alert resolves
- email and webhook sinks
- custom prompts

## License

Copyright (c) 2026 axshx. [GPL-3.0](LICENSE).
