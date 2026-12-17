// Copyright (c) 2026 DDN. All rights reserved.
// Use of this source code is governed by a MIT-style
// license that can be found in the LICENSE file.

use std::{
    io,
    net::{Ipv4Addr, Ipv6Addr, SocketAddr},
};
use tokio::net::TcpListener;

/// Binds a listener on all interfaces for `port`.
///
/// Prefers `[::]`, which accepts both IPv6 and IPv4 connections on dual-stack hosts,
/// and falls back to `0.0.0.0` when IPv6 is unavailable.
pub async fn bind(port: u16) -> io::Result<TcpListener> {
    bind_with_fallback(
        SocketAddr::from((Ipv6Addr::UNSPECIFIED, port)),
        SocketAddr::from((Ipv4Addr::UNSPECIFIED, port)),
    )
    .await
}

async fn bind_with_fallback(primary: SocketAddr, fallback: SocketAddr) -> io::Result<TcpListener> {
    match TcpListener::bind(primary).await {
        Ok(listener) => Ok(listener),
        Err(e) => {
            tracing::warn!("Could not listen on {primary}: {e}. Listening on {fallback} instead");

            TcpListener::bind(fallback).await
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LOCALHOST_ANY_PORT: SocketAddr =
        SocketAddr::new(std::net::IpAddr::V4(Ipv4Addr::LOCALHOST), 0);

    #[tokio::test]
    async fn test_bind_all_interfaces() {
        let listener = bind(0).await.unwrap();
        let addr = listener.local_addr().unwrap();

        assert!(addr.ip().is_unspecified(), "{addr} is not unspecified");
        assert_ne!(addr.port(), 0);
    }

    #[tokio::test]
    async fn test_bind_primary() {
        let listener = bind_with_fallback(LOCALHOST_ANY_PORT, LOCALHOST_ANY_PORT)
            .await
            .unwrap();

        assert_eq!(listener.local_addr().unwrap().ip(), Ipv4Addr::LOCALHOST);
    }

    #[tokio::test]
    async fn test_bind_falls_back_when_primary_unavailable() {
        let taken = TcpListener::bind(LOCALHOST_ANY_PORT).await.unwrap();
        let taken_addr = taken.local_addr().unwrap();

        let listener = bind_with_fallback(taken_addr, LOCALHOST_ANY_PORT)
            .await
            .unwrap();
        let addr = listener.local_addr().unwrap();

        assert_eq!(addr.ip(), Ipv4Addr::LOCALHOST);
        assert_ne!(addr.port(), taken_addr.port());
    }

    #[tokio::test]
    async fn test_bind_fails_when_both_unavailable() {
        let taken = TcpListener::bind(LOCALHOST_ANY_PORT).await.unwrap();
        let taken_addr = taken.local_addr().unwrap();

        let err = bind_with_fallback(taken_addr, taken_addr)
            .await
            .unwrap_err();

        assert_eq!(err.kind(), io::ErrorKind::AddrInUse);
    }
}
