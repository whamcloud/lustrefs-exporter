// Copyright (c) 2025 DDN. All rights reserved.
// Use of this source code is governed by a MIT-style
// license that can be found in the LICENSE file.

use clap::Parser;
use lustrefs_exporter::{Error, dump_stats, routes::app};
use std::net::{Ipv4Addr, Ipv6Addr};
use tokio::net::TcpListener;

const LUSTREFS_EXPORTER_PORT: &str = "32221";

#[derive(Debug, Parser)]
pub struct CommandOpts {
    /// Port that exporter will listen to
    #[clap(short, long, env = "LUSTREFS_EXPORTER_PORT", default_value = LUSTREFS_EXPORTER_PORT)]
    pub port: u16,

    /// Dump stats as raw string and exit
    #[clap(long, hide = true)]
    dump: bool,
}

#[tokio::main]
async fn main() -> Result<(), Error> {
    tracing_subscriber::fmt::init();

    let opts = CommandOpts::parse();

    if opts.dump {
        dump_stats().await?;
    } else {
        let listener = match TcpListener::bind((Ipv6Addr::UNSPECIFIED, opts.port)).await {
            Ok(listener) => listener,
            Err(e) => {
                tracing::warn!(
                    "Could not listen on [::]:{}: {e}. Listening on IPv4 only",
                    opts.port
                );

                TcpListener::bind((Ipv4Addr::UNSPECIFIED, opts.port)).await?
            }
        };

        tracing::info!("Listening on http://{}/metrics", listener.local_addr()?);

        axum::serve(listener, app()).await?;
    }

    Ok(())
}
