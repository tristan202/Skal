// Port forwarding for en terminalsession, én pr. linje i hostens "forwards":
//   L 8080:localhost:80    lokal port 8080 -> localhost:80 set fra serveren
//   R 9000:localhost:3000  port 9000 på serveren -> localhost:3000 på denne pc
//   D 1080                 SOCKS5-proxy på lokal port 1080 gennem serveren
// Lokale porte lytter kun på 127.0.0.1.
use crate::ssh::{Conn, Remap};
use serde_json::{json, Value};
use std::sync::Arc;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::task::AbortHandle;

#[derive(Debug, PartialEq)]
pub enum Fwd {
    Local(u16, String, u16),
    Remote(u16, String, u16),
    Socks(u16),
}

fn parse_line(l: &str) -> Option<Fwd> {
    let l = l.trim().trim_start_matches('-');
    let kind = l.chars().next()?.to_ascii_uppercase();
    let rest = l[1..].trim();
    let port = |s: &str| s.trim().parse::<u16>().ok().filter(|p| *p > 0);
    if kind == 'D' {
        return port(rest).map(Fwd::Socks);
    }
    let mut it = rest.split(':');
    let (p, host, hp) = (port(it.next()?)?, it.next()?.trim().to_string(), port(it.next()?)?);
    if host.is_empty() || it.next().is_some() {
        return None;
    }
    match kind {
        'L' => Some(Fwd::Local(p, host, hp)),
        'R' => Some(Fwd::Remote(p, host, hp)),
        _ => None,
    }
}

// Linjer uden indhold eller med # springes over
pub fn parse(spec: &str) -> Vec<(String, Option<Fwd>)> {
    spec.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(|l| (l.to_string(), parse_line(l)))
        .collect()
}

// Lyttere stoppes, når sessionen forsvinder
#[derive(Default)]
pub struct Tasks(pub Vec<AbortHandle>);
impl Drop for Tasks {
    fn drop(&mut self) {
        self.0.iter().for_each(AbortHandle::abort);
    }
}

// Starter alle; resultatet pr. linje: { spec, ok, err? }
pub async fn start(conn: &Arc<Conn>, remote: &Remap, spec: &str) -> (Tasks, Vec<Value>) {
    let mut tasks = Tasks::default();
    let mut status = Vec::new();
    for (line, f) in parse(spec) {
        let res: Result<(), String> = match f {
            None => Err("invalid".into()),
            Some(Fwd::Remote(p, host, hp)) => match conn.tcpip_forward("localhost", p as u32).await {
                Ok(bound) => {
                    remote.lock().unwrap().insert(if bound == 0 { p as u32 } else { bound }, (host, hp));
                    Ok(())
                }
                Err(e) => Err(e.to_string()),
            },
            Some(f) => {
                let lp = match f {
                    Fwd::Local(p, ..) | Fwd::Socks(p) => p,
                    Fwd::Remote(..) => unreachable!(),
                };
                match TcpListener::bind(("127.0.0.1", lp)).await {
                    Ok(l) => {
                        tasks.0.push(tokio::spawn(serve(l, conn.clone(), f)).abort_handle());
                        Ok(())
                    }
                    Err(e) => Err(e.to_string()),
                }
            }
        };
        status.push(match res {
            Ok(()) => json!({ "spec": line, "ok": true }),
            Err(e) => json!({ "spec": line, "ok": false, "err": e }),
        });
    }
    (tasks, status)
}

async fn serve(l: TcpListener, conn: Arc<Conn>, f: Fwd) {
    let f = Arc::new(f);
    while let Ok((mut tcp, peer)) = l.accept().await {
        let (conn, f) = (conn.clone(), f.clone());
        tokio::spawn(async move {
            let target = match &*f {
                Fwd::Local(_, h, p) => (h.clone(), *p),
                _ => match socks_request(&mut tcp).await {
                    Ok(t) => t,
                    Err(_) => return,
                },
            };
            let ch = conn.channel_open_direct_tcpip(target.0, target.1 as u32, peer.ip().to_string(), peer.port() as u32).await;
            if matches!(*f, Fwd::Socks(_)) {
                // Svar til SOCKS-klienten: 0 = forbundet, 5 = afvist
                let code = if ch.is_ok() { 0 } else { 5 };
                if tcp.write_all(&[5, code, 0, 1, 0, 0, 0, 0, 0, 0]).await.is_err() {
                    return;
                }
            }
            if let Ok(ch) = ch {
                let mut s = ch.into_stream();
                let _ = tokio::io::copy_bidirectional(&mut tcp, &mut s).await;
            }
        });
    }
}

// SOCKS5 uden login, kun CONNECT. Giver (host, port) tilbage.
async fn socks_request<S: AsyncRead + AsyncWrite + Unpin>(s: &mut S) -> std::io::Result<(String, u16)> {
    let bad = || std::io::Error::other("socks");
    let mut h = [0u8; 2];
    s.read_exact(&mut h).await?;
    if h[0] != 5 {
        return Err(bad());
    }
    let mut methods = vec![0u8; h[1] as usize];
    s.read_exact(&mut methods).await?;
    s.write_all(&[5, 0]).await?;
    let mut r = [0u8; 4];
    s.read_exact(&mut r).await?;
    if r[0] != 5 || r[1] != 1 {
        s.write_all(&[5, 7, 0, 1, 0, 0, 0, 0, 0, 0]).await?;
        return Err(bad());
    }
    let host = match r[3] {
        1 => {
            let mut a = [0u8; 4];
            s.read_exact(&mut a).await?;
            std::net::Ipv4Addr::from(a).to_string()
        }
        3 => {
            let n = s.read_u8().await? as usize;
            let mut a = vec![0u8; n];
            s.read_exact(&mut a).await?;
            String::from_utf8(a).map_err(|_| bad())?
        }
        4 => {
            let mut a = [0u8; 16];
            s.read_exact(&mut a).await?;
            std::net::Ipv6Addr::from(a).to_string()
        }
        _ => return Err(bad()),
    };
    Ok((host, s.read_u16().await?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_specs() {
        let p = parse("L 8080:localhost:80\n-R9000:127.0.0.1:3000\n# kommentar\n\nd 1080\nL 80:x\nX 1:a:2");
        let f: Vec<_> = p.into_iter().map(|(_, f)| f).collect();
        assert_eq!(
            f,
            vec![
                Some(Fwd::Local(8080, "localhost".into(), 80)),
                Some(Fwd::Remote(9000, "127.0.0.1".into(), 3000)),
                Some(Fwd::Socks(1080)),
                None,
                None
            ]
        );
    }

    #[tokio::test]
    async fn socks_domain_request() {
        let (mut client, mut server) = tokio::io::duplex(256);
        let t = tokio::spawn(async move { socks_request(&mut server).await.unwrap() });
        client.write_all(&[5, 1, 0]).await.unwrap();
        let mut ok = [0u8; 2];
        client.read_exact(&mut ok).await.unwrap();
        assert_eq!(ok, [5, 0]);
        client.write_all(&[5, 1, 0, 3, 7]).await.unwrap();
        client.write_all(b"example").await.unwrap();
        client.write_all(&443u16.to_be_bytes()).await.unwrap();
        assert_eq!(t.await.unwrap(), ("example".to_string(), 443));
    }
}
