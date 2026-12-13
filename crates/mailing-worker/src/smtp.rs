use crate::protocol::{MessageJob, SmtpConfig};
use anyhow::{anyhow, Context, Result};
use lettre::message::header::{ContentType, HeaderName, HeaderValue};
use lettre::message::{Mailbox, Message, MultiPart, SinglePart};
use lettre::transport::smtp::authentication::Credentials;
use lettre::transport::smtp::client::{Tls, TlsParameters};
use lettre::{AsyncSmtpTransport, AsyncTransport, Tokio1Executor};
use std::str::FromStr;

pub async fn send_message(
    smtp: Option<&SmtpConfig>,
    job: &MessageJob,
    subject: &str,
    body: &str,
    alt_body: &str,
    dry_run: bool,
) -> Result<()> {
    let email = build_message(job, subject, body, alt_body)?;
    if dry_run {
        // Force MIME build for hot-path coverage without network.
        let _ = email.formatted();
        return Ok(());
    }

    let smtp = smtp.ok_or_else(|| anyhow!("smtp config required"))?;
    let mailer = build_transport(smtp).await?;
    mailer.send(email).await.context("smtp send")?;
    Ok(())
}

fn build_message(
    job: &MessageJob,
    subject: &str,
    body: &str,
    alt_body: &str,
) -> Result<Message> {
    let from = Mailbox::from_str(&job.from).context("from address")?;
    let to = Mailbox::from_str(&job.to).context("to address")?;

    let builder = Message::builder().from(from).to(to).subject(subject);

    let mut msg = match job.content_type.as_str() {
        "plain" => builder
            .singlepart(SinglePart::builder().header(ContentType::TEXT_PLAIN).body(body.to_string()))
            .context("plain message")?,
        _ if !alt_body.is_empty() => builder
            .multipart(
                MultiPart::alternative()
                    .singlepart(
                        SinglePart::builder()
                            .header(ContentType::TEXT_PLAIN)
                            .body(alt_body.to_string()),
                    )
                    .singlepart(
                        SinglePart::builder()
                            .header(ContentType::TEXT_HTML)
                            .body(body.to_string()),
                    ),
            )
            .context("multipart message")?,
        _ => builder
            .singlepart(SinglePart::builder().header(ContentType::TEXT_HTML).body(body.to_string()))
            .context("html message")?,
    };

    for (k, v) in &job.headers {
        let name = HeaderName::new_from_ascii(k.clone())
            .map_err(|_| anyhow!("invalid header name: {k}"))?;
        msg.headers_mut()
            .insert_raw(HeaderValue::new(name, v.clone()));
    }

    Ok(msg)
}

async fn build_transport(smtp: &SmtpConfig) -> Result<AsyncSmtpTransport<Tokio1Executor>> {
    let builder = match smtp.tls.as_str() {
        "none" => AsyncSmtpTransport::<Tokio1Executor>::builder_dangerous(&smtp.host)
            .port(smtp.port),
        "tls" => {
            let tls = TlsParameters::new(smtp.host.clone()).context("tls params")?;
            AsyncSmtpTransport::<Tokio1Executor>::relay(&smtp.host)?
                .port(smtp.port)
                .tls(Tls::Wrapper(tls))
        }
        _ => {
            // starttls (default) and unknown values
            let tls = TlsParameters::new(smtp.host.clone()).context("tls params")?;
            AsyncSmtpTransport::<Tokio1Executor>::relay(&smtp.host)?
                .port(smtp.port)
                .tls(Tls::Required(tls))
        }
    };

    let builder = if !smtp.username.is_empty() {
        builder.credentials(Credentials::new(
            smtp.username.clone(),
            smtp.password.clone(),
        ))
    } else {
        builder
    };

    let builder = if let Some(hello) = &smtp.hello_hostname {
        builder.hello_name(lettre::transport::smtp::extension::ClientId::Domain(
            hello.clone(),
        ))
    } else {
        builder
    };

    Ok(builder.build())
}

pub fn validate_smtp(smtp: Option<&SmtpConfig>, dry_run: bool) -> Result<()> {
    if dry_run {
        return Ok(());
    }
    let s = smtp.ok_or_else(|| anyhow!("smtp config required when dry_run=false"))?;
    if s.host.is_empty() {
        return Err(anyhow!("smtp.host is empty"));
    }
    Ok(())
}
