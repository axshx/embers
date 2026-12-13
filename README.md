<h1>embe<span style="color: #B65D32;">rs</span></h1>

A read-only alert reporter for a single server. Embers polls host and Docker metrics, evaluates threshold alerts, has an LLM agent triage what fired (using read-only tools), and sends a structured report to your sinks. Each alert fires once and (WIP) sends a short notice when it resolves). 

## Sinks

- **Currently Supported:** Discord, Slack, Telegram
- **Planned:** Email (via SMTP), Webhook

## Configuration

Copy `config.example.toml` to `config.toml` in the repo root and fill it in. Secrets live only in config.toml, which is gitignored.

### Run

`cargo run .`

## License

Copyright (c) 2026 axshx. [GPL-3.0](LICENSE).
