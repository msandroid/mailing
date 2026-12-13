use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;

pub const MAX_FRAME: u32 = 32 * 1024 * 1024;

#[derive(Debug, Clone, Deserialize)]
pub struct Request {
    pub id: String,
    pub op: Op,
    #[serde(default)]
    pub dry_run: bool,
    #[serde(default)]
    pub smtp: Option<SmtpConfig>,
    #[serde(default)]
    pub messages: Vec<MessageJob>,
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Op {
    Ping,
    Render,
    Send,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SmtpConfig {
    pub host: String,
    pub port: u16,
    #[serde(default)]
    pub username: String,
    #[serde(default)]
    pub password: String,
    /// none | starttls | tls
    #[serde(default = "default_tls")]
    pub tls: String,
    #[serde(default)]
    pub hello_hostname: Option<String>,
}

fn default_tls() -> String {
    "starttls".into()
}

#[derive(Debug, Clone, Deserialize)]
pub struct MessageJob {
    pub subscriber_id: i64,
    #[serde(default = "default_engine")]
    pub engine: String,
    pub from: String,
    pub to: String,
    #[serde(default)]
    pub subject: String,
    #[serde(default)]
    pub body: String,
    #[serde(default)]
    pub alt_body: String,
    #[serde(default = "default_content_type")]
    pub content_type: String,
    #[serde(default)]
    pub headers: HashMap<String, String>,
    #[serde(default)]
    pub subject_tpl: String,
    #[serde(default)]
    pub body_tpl: String,
    #[serde(default)]
    pub alt_body_tpl: String,
    #[serde(default)]
    pub context: Value,
    #[serde(default)]
    pub track: TrackConfig,
}

fn default_engine() -> String {
    "pre_rendered".into()
}

fn default_content_type() -> String {
    "html".into()
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct TrackConfig {
    #[serde(default)]
    pub disable: bool,
    #[serde(default)]
    pub view_url: String,
    #[serde(default)]
    pub root_url: String,
    #[serde(default)]
    pub link_track_prefix: String,
    #[serde(default)]
    pub unsub_url: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct Response {
    pub id: String,
    pub ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    #[serde(default)]
    pub results: Vec<MessageResult>,
}

#[derive(Debug, Clone, Serialize)]
pub struct MessageResult {
    pub subscriber_id: i64,
    pub ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subject: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}
