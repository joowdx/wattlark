use std::process::ExitCode;
use std::sync::Arc;
use std::time::Duration;

use wattlark_server::config::Config;
use wattlark_server::time::SystemClock;
use wattlark_server::{App, BuildOptions, serve};

#[tokio::main]
async fn main() -> ExitCode {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info,sqlx=warn".into()),
        )
        .init();
    match run().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("wattlark-server: {e}");
            ExitCode::FAILURE
        }
    }
}

async fn run() -> Result<(), Box<dyn std::error::Error>> {
    let config = Config::from_env()?;
    let free_space = Arc::new(wattlark_server::retention::DiskFreeSpace(config.data_dir()));
    let app = App::build(BuildOptions {
        config,
        clock: Arc::new(SystemClock::new()),
        registry: wattlark_drivers::DriverRegistry::with_defaults(),
        netdiag: Arc::new(wattlark_server::netdiag::OsNetDiag::system()),
        writer_window: Duration::from_secs(1),
        free_space,
    })
    .await?;
    serve(&app, async {
        let _ = tokio::signal::ctrl_c().await;
    })
    .await?;
    app.shutdown().await;
    Ok(())
}
