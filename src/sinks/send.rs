use reqwest::Client;
use rig::serde_json::{Value, json};
use serde::Deserialize;

use crate::sinks::formatter::{to_markdown, to_plain};
use crate::triage::report::{AlertReport, Severity};

const DISCORD_TITLE_LIMIT: usize = 256;
const DISCORD_DESCRIPTION_LIMIT: usize = 4096;
const TELEGRAM_TEXT_LIMIT: usize = 4096;

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "lowercase", deny_unknown_fields)]
pub enum Sink {
    Discord { url: String },
    Slack { url: String },
    Telegram { bot_token: String, chat_id: String },
}

// one failing sink shouldn't stop the rest
pub async fn send_all(client: &Client, sinks: &[Sink], report: &AlertReport) {
    for sink in sinks {
        if let Err(e) = send(client, sink, report).await {
            // without_url so the telegram bot token doesn't end up in logs
            eprintln!("{} sink failed: {}", sink_name(sink), e.without_url());
        }
    }
}

async fn send(client: &Client, sink: &Sink, report: &AlertReport) -> Result<(), reqwest::Error> {
    let (url, body) = match sink {
        Sink::Discord { url } => (url.clone(), discord_body(report)),
        Sink::Slack { url } => (url.clone(), json!({ "text": slack_escape(&to_plain(report)) })),
        Sink::Telegram { bot_token, chat_id } => (
            format!("https://api.telegram.org/bot{bot_token}/sendMessage"),
            json!({ "chat_id": chat_id, "text": truncate(&to_plain(report), TELEGRAM_TEXT_LIMIT) }),
        ),
    };
    client.post(url).json(&body).send().await?.error_for_status()?;
    Ok(())
}

fn discord_body(report: &AlertReport) -> Value {
    let color = match report.severity {
        Severity::Info => 0x3498db,
        Severity::Warning => 0xf1c40f,
        Severity::Critical => 0xe74c3c,
    };
    json!({
        // model text could contain @everyone
        "allowed_mentions": { "parse": [] },
        "embeds": [{
            "title": truncate(&report.title, DISCORD_TITLE_LIMIT),
            "description": truncate(&to_markdown(report), DISCORD_DESCRIPTION_LIMIT),
            "color": color,
        }],
    })
}

// slack reads <...> as links and mentions
fn slack_escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

fn truncate(text: &str, max_chars: usize) -> String {
    if text.chars().count() <= max_chars {
        return text.to_string();
    }
    let mut out: String = text.chars().take(max_chars - 1).collect();
    out.push('…');
    out
}

fn sink_name(sink: &Sink) -> &'static str {
    match sink {
        Sink::Discord { .. } => "discord",
        Sink::Slack { .. } => "slack",
        Sink::Telegram { .. } => "telegram",
    }
}
