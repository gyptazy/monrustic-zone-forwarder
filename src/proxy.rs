//! TCP relay: accepts agent connections and forwards them to the upstream server.
//!
//! The Noise protocol handshake is end-to-end between the agent and the server.
//! The forwarder moves raw bytes and cannot decrypt any agent traffic.

use std::{net::SocketAddr, sync::Arc, time::Duration};

use anyhow::{Context, Result};
use socket2::{Domain, Protocol, Socket, Type};
use tokio::{
    net::{TcpListener, TcpStream},
    sync::Semaphore,
};

use crate::config::Config;

const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);

/// Creates a TCP listener. IPv6 sockets are set to v6-only so "0.0.0.0" and
/// "[::]" can be bound side by side on the same port.
fn bind(addr: SocketAddr) -> Result<TcpListener> {
    let domain = if addr.is_ipv6() { Domain::IPV6 } else { Domain::IPV4 };
    let socket = Socket::new(domain, Type::STREAM, Some(Protocol::TCP))?;
    if addr.is_ipv6() {
        socket.set_only_v6(true)?;
    }
    socket.set_reuse_address(true)?;
    socket.set_nonblocking(true)?;
    socket.bind(&addr.into())?;
    socket.listen(1024)?;
    Ok(TcpListener::from_std(socket.into())?)
}

pub async fn run(cfg: Config) -> Result<()> {
    let upstream = Arc::new(cfg.upstream.clone());
    let allowed = Arc::new(cfg.allowed_sources.clone());
    let limit = Arc::new(Semaphore::new(cfg.max_connections));

    for addr in cfg.listen {
        let listener = bind(addr).with_context(|| format!("binding to {addr}"))?;
        tracing::info!("listening for agent connections on {addr}");

        let (upstream, allowed, limit) = (upstream.clone(), allowed.clone(), limit.clone());
        tokio::spawn(async move {
            loop {
                let (stream, peer) = match listener.accept().await {
                    Ok(c) => c,
                    Err(e) => {
                        tracing::warn!("accept error on {addr}: {e}");
                        tokio::time::sleep(Duration::from_millis(100)).await;
                        continue;
                    }
                };

                if !allowed.is_empty() && !allowed.iter().any(|n| n.contains(&peer.ip())) {
                    tracing::warn!("rejected {peer}: not in allowed_sources");
                    continue;
                }

                let Ok(permit) = limit.clone().try_acquire_owned() else {
                    tracing::warn!("connection limit reached ({} max), rejecting {peer}", limit.available_permits() + 1);
                    continue;
                };

                let upstream = upstream.clone();
                tokio::spawn(async move {
                    if let Err(e) = relay(stream, peer, &upstream).await {
                        tracing::debug!("relay {peer} closed: {e}");
                    }
                    drop(permit);
                });
            }
        });
    }

    // Listeners run on spawned tasks; block here until shutdown signal.
    std::future::pending::<()>().await;
    Ok(())
}

async fn relay(mut agent: TcpStream, peer: SocketAddr, upstream: &str) -> Result<()> {
    agent.set_nodelay(true)?;

    let mut server = tokio::time::timeout(CONNECT_TIMEOUT, TcpStream::connect(upstream))
        .await
        .with_context(|| format!("connecting to upstream {upstream}: timed out"))?
        .with_context(|| format!("connecting to upstream {upstream}"))?;
    server.set_nodelay(true)?;

    tracing::info!("forwarding {peer} → {upstream}");
    tokio::io::copy_bidirectional(&mut agent, &mut server).await?;
    Ok(())
}
