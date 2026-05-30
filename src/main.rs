mod cli;
mod client;
mod coverage;
mod dispatch;

use anyhow::Result;
use clap::Parser;
use cli::Cli;
use client::BudaClient;
use dispatch::dispatch;

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    let client = BudaClient::new(
        cli.base_url,
        cli.api_key,
        cli.system_admin_key,
        cli.embed_token,
    )?;
    let response = dispatch(&client, cli.command).await?;
    println!("{}", serde_json::to_string_pretty(&response)?);
    Ok(())
}
