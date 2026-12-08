use std::path::Path;

use rmcp::{ServiceExt, transport::TokioChildProcess};
use tokio::process::Command;

pub async fn check_connection(server_path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let transport = TokioChildProcess::new(Command::new(server_path))?;

    let client = ().serve(transport).await?;

    println!("Connected MCP server: {:#?}", client.peer_info());

    client.cancel().await?;

    Ok(())
}
