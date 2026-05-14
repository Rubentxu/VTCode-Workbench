//! Binary entry point for the VTCode web server.

use anyhow::Result;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env().add_directive("info".parse()?))
        .init();

    let addr = "127.0.0.1:3000";
    // Static files from Leptos trunk build
    let static_dir = "../vtcode-workbench-leptos/dist";

    vtcode_web_server::run_server(addr, static_dir).await
}
