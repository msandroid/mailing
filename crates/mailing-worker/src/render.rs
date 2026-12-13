use crate::protocol::MessageJob;
use anyhow::{anyhow, Context, Result};
use minijinja::{Environment, Value};
use serde_json::json;
use std::sync::Arc;

/// Render subject/body for a job. Pre-rendered jobs are returned as-is.
pub fn render_job(job: &MessageJob) -> Result<(String, String, String)> {
    match job.engine.as_str() {
        "pre_rendered" => Ok((
            job.subject.clone(),
            job.body.clone(),
            job.alt_body.clone(),
        )),
        "minijinja" => render_minijinja(job),
        other => Err(anyhow!("unknown engine: {other}")),
    }
}

fn render_minijinja(job: &MessageJob) -> Result<(String, String, String)> {
    let track = Arc::new(job.track.clone());
    let mut env = Environment::new();

    let track_view = {
        let track = Arc::clone(&track);
        move || -> String {
            if track.disable || track.view_url.is_empty() {
                return String::new();
            }
            format!(
                r#"<img src="{}" width="1" height="1" style="display:none;max-height:0;max-width:0;opacity:0" alt="">"#,
                track.view_url
            )
        }
    };
    env.add_function("TrackView", track_view);

    let track_link = {
        let track = Arc::clone(&track);
        move |url: String| -> String {
            if track.disable || track.link_track_prefix.is_empty() {
                return url;
            }
            format!("{}{}", track.link_track_prefix, urlencoding_minimal(&url))
        }
    };
    env.add_function("TrackLink", track_link);

    let unsub = {
        let track = Arc::clone(&track);
        let fallback = job
            .context
            .get("unsub_url")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        move || -> String {
            if !track.unsub_url.is_empty() {
                track.unsub_url.clone()
            } else {
                fallback.clone()
            }
        }
    };
    env.add_function("UnsubscribeURL", unsub);

    let root = {
        let root = track.root_url.clone();
        move || -> String { root.clone() }
    };
    env.add_function("RootURL", root);

    env.add_function("Date", |layout: Option<String>| -> String {
        let now = chrono_lite_now();
        match layout.as_deref() {
            Some("RFC822Z") | Some("rfc822z") => now,
            Some(l) if !l.is_empty() => format!("{now} ({l})"),
            _ => now,
        }
    });

    let ctx = build_context(job)?;

    let subject = if job.subject_tpl.is_empty() {
        job.subject.clone()
    } else {
        env.render_str(&job.subject_tpl, ctx.clone())
            .context("subject_tpl")?
    };

    let body = if job.body_tpl.is_empty() {
        job.body.clone()
    } else {
        env.render_str(&job.body_tpl, ctx.clone())
            .context("body_tpl")?
    };

    let alt = if job.alt_body_tpl.is_empty() {
        job.alt_body.clone()
    } else {
        env.render_str(&job.alt_body_tpl, ctx)
            .context("alt_body_tpl")?
    };

    Ok((subject, body, alt))
}

fn build_context(job: &MessageJob) -> Result<Value> {
    // Allow either a full object context or empty (build from track alone).
    if job.context.is_null() || job.context == json!({}) {
        return Ok(Value::from_serialize(json!({
            "Subscriber": {},
            "Campaign": {},
            "unsub_url": job.track.unsub_url,
        })));
    }
    Ok(Value::from_serialize(&job.context))
}

fn urlencoding_minimal(s: &str) -> String {
    s.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                (b as char).to_string()
            }
            _ => format!("%{b:02X}"),
        })
        .collect()
}

fn chrono_lite_now() -> String {
    // Avoid extra chrono dep; UTC-ish stamp is enough for templates/bench.
    use std::time::{SystemTime, UNIX_EPOCH};
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    format!("{secs}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::TrackConfig;
    use serde_json::json;

    #[test]
    fn pre_rendered_passthrough() {
        let job = MessageJob {
            subscriber_id: 1,
            engine: "pre_rendered".into(),
            from: "a@b.c".into(),
            to: "d@e.f".into(),
            subject: "S".into(),
            body: "B".into(),
            alt_body: "A".into(),
            content_type: "html".into(),
            headers: Default::default(),
            subject_tpl: String::new(),
            body_tpl: String::new(),
            alt_body_tpl: String::new(),
            context: json!({}),
            track: TrackConfig::default(),
        };
        let (s, b, a) = render_job(&job).unwrap();
        assert_eq!((s, b, a), ("S".into(), "B".into(), "A".into()));
    }

    #[test]
    fn bench_msgs_per_sec_smoke() {
        let job = MessageJob {
            subscriber_id: 1,
            engine: "minijinja".into(),
            from: "a@b.c".into(),
            to: "user@example.com".into(),
            subject: String::new(),
            body: String::new(),
            alt_body: String::new(),
            content_type: "html".into(),
            headers: Default::default(),
            subject_tpl: "Hi {{ Subscriber.name }}".into(),
            body_tpl: "<p>{{ TrackView() }} Hello {{ Subscriber.email }}</p>".into(),
            alt_body_tpl: String::new(),
            context: json!({
                "Subscriber": { "name": "Ada", "email": "ada@example.com" },
                "Campaign": { "uuid": "c1" }
            }),
            track: crate::protocol::TrackConfig {
                view_url: "https://view.test/pixel".into(),
                ..Default::default()
            },
        };
        let n = 2_000;
        let start = std::time::Instant::now();
        for _ in 0..n {
            let _ = render_job(&job).unwrap();
        }
        let elapsed = start.elapsed().as_secs_f64().max(1e-9);
        let rate = n as f64 / elapsed;
        eprintln!("minijinja render rate: {rate:.0} msgs/sec ({n} in {elapsed:.3}s)");
        assert!(rate > 100.0, "expected >100 msgs/sec, got {rate}");
    }

    #[test]
    fn minijinja_track_and_fields() {
        let job = MessageJob {
            subscriber_id: 1,
            engine: "minijinja".into(),
            from: "a@b.c".into(),
            to: "user@example.com".into(),
            subject: String::new(),
            body: String::new(),
            alt_body: String::new(),
            content_type: "html".into(),
            headers: Default::default(),
            subject_tpl: "Hi {{ Subscriber.name }}".into(),
            body_tpl: "{{ TrackView() }}{{ Subscriber.email }} {{ TrackLink('https://x.test') }} {{ UnsubscribeURL() }}".into(),
            alt_body_tpl: String::new(),
            context: json!({
                "Subscriber": { "name": "Ada", "email": "ada@example.com", "uuid": "u1" },
                "Campaign": { "uuid": "c1", "name": "N" },
                "unsub_url": "https://unsub.test"
            }),
            track: TrackConfig {
                disable: false,
                view_url: "https://view.test/pixel".into(),
                root_url: "https://root.test".into(),
                link_track_prefix: "https://trk.test/?u=".into(),
                unsub_url: "https://unsub.test".into(),
            },
        };
        let (s, b, _) = render_job(&job).unwrap();
        assert_eq!(s, "Hi Ada");
        assert!(b.contains("ada@example.com"));
        assert!(b.contains("https://view.test/pixel"));
        assert!(b.contains("https://trk.test/?u="));
        assert!(b.contains("https://unsub.test"));
    }
}
