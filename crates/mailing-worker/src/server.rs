use crate::protocol::{MessageResult, Op, Request, Response, MAX_FRAME};
use crate::render::render_job;
use crate::smtp::{send_message, validate_smtp};
use anyhow::{anyhow, Context, Result};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tracing::{error, info};

pub async fn serve_tcp(addr: &str) -> Result<()> {
    let listener = TcpListener::bind(addr).await.context("bind")?;
    info!("mailing-worker listening on tcp://{addr}");
    loop {
        let (stream, peer) = listener.accept().await?;
        info!("connection from {peer}");
        tokio::spawn(async move {
            if let Err(e) = handle_conn(stream).await {
                error!("connection error: {e:#}");
            }
        });
    }
}

#[cfg(unix)]
pub async fn serve_unix(path: &str) -> Result<()> {
    use tokio::net::UnixListener;
    let _ = std::fs::remove_file(path);
    let listener = UnixListener::bind(path).context("bind unix")?;
    info!("mailing-worker listening on unix://{path}");
    loop {
        let (stream, _) = listener.accept().await?;
        tokio::spawn(async move {
            if let Err(e) = handle_unix(stream).await {
                error!("connection error: {e:#}");
            }
        });
    }
}

#[cfg(unix)]
async fn handle_unix(mut stream: tokio::net::UnixStream) -> Result<()> {
    loop {
        let req = match read_frame(&mut stream).await {
            Ok(r) => r,
            Err(e) if e.to_string().contains("eof") => return Ok(()),
            Err(e) => return Err(e),
        };
        let resp = process(req).await;
        write_frame(&mut stream, &resp).await?;
    }
}

async fn handle_conn(mut stream: TcpStream) -> Result<()> {
    loop {
        let req = match read_frame(&mut stream).await {
            Ok(r) => r,
            Err(e) if e.to_string().contains("eof") => return Ok(()),
            Err(e) => return Err(e),
        };
        let resp = process(req).await;
        write_frame(&mut stream, &resp).await?;
    }
}

async fn read_frame<R: AsyncReadExt + Unpin>(r: &mut R) -> Result<Request> {
    let mut len_buf = [0u8; 4];
    match r.read_exact(&mut len_buf).await {
        Ok(_) => {}
        Err(e) if e.kind() == std::io::ErrorKind::UnexpectedEof => {
            return Err(anyhow!("eof"));
        }
        Err(e) => return Err(e.into()),
    }
    let len = u32::from_be_bytes(len_buf);
    if len == 0 || len > MAX_FRAME {
        return Err(anyhow!("invalid frame length {len}"));
    }
    let mut buf = vec![0u8; len as usize];
    r.read_exact(&mut buf).await?;
    let req: Request = serde_json::from_slice(&buf).context("decode request")?;
    Ok(req)
}

async fn write_frame<W: AsyncWriteExt + Unpin>(w: &mut W, resp: &Response) -> Result<()> {
    let body = serde_json::to_vec(resp)?;
    if body.len() as u32 > MAX_FRAME {
        return Err(anyhow!("response too large"));
    }
    w.write_all(&(body.len() as u32).to_be_bytes()).await?;
    w.write_all(&body).await?;
    w.flush().await?;
    Ok(())
}

async fn process(req: Request) -> Response {
    match req.op {
        Op::Ping => Response {
            id: req.id,
            ok: true,
            error: None,
            results: vec![],
        },
        Op::Render | Op::Send => process_messages(req).await,
    }
}

async fn process_messages(req: Request) -> Response {
    if let Err(e) = validate_smtp(req.smtp.as_ref(), req.dry_run || req.op == Op::Render) {
        return Response {
            id: req.id,
            ok: false,
            error: Some(e.to_string()),
            results: vec![],
        };
    }

    let mut results = Vec::with_capacity(req.messages.len());
    let mut all_ok = true;

    for job in &req.messages {
        match render_job(job) {
            Ok((subject, body, alt)) => {
                if req.op == Op::Send {
                    let send_res = send_message(
                        req.smtp.as_ref(),
                        job,
                        &subject,
                        &body,
                        &alt,
                        req.dry_run,
                    )
                    .await;

                    match send_res {
                        Ok(()) => results.push(MessageResult {
                            subscriber_id: job.subscriber_id,
                            ok: true,
                            subject: Some(subject),
                            body: Some(body),
                            error: None,
                        }),
                        Err(e) => {
                            all_ok = false;
                            results.push(MessageResult {
                                subscriber_id: job.subscriber_id,
                                ok: false,
                                subject: Some(subject),
                                body: Some(body),
                                error: Some(e.to_string()),
                            });
                        }
                    }
                } else {
                    results.push(MessageResult {
                        subscriber_id: job.subscriber_id,
                        ok: true,
                        subject: Some(subject),
                        body: Some(body),
                        error: None,
                    });
                }
            }
            Err(e) => {
                all_ok = false;
                results.push(MessageResult {
                    subscriber_id: job.subscriber_id,
                    ok: false,
                    subject: None,
                    body: None,
                    error: Some(e.to_string()),
                });
            }
        }
    }

    Response {
        id: req.id,
        ok: all_ok,
        error: None,
        results,
    }
}
