use std::path::Path;

use rmcp::model::{ReadResourceRequestParams, ResourceContents};
use rmcp::{ServiceExt, transport::TokioChildProcess};
use tokio::process::Command;

pub async fn check_connection(server_path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let transport = TokioChildProcess::new(Command::new(server_path))?;

    let client = ().serve(transport).await?;

    println!("Connected MCP server: {:#?}", client.peer_info());

    let profile_resource_result = client
        .read_resource(ReadResourceRequestParams::new("profile://about"))
        .await;

    let shutdown_result = client.cancel().await;

    let profile_resource = profile_resource_result?;
    shutdown_result?;

    for content in profile_resource.contents {
        match content {
            ResourceContents::TextResourceContents { uri, text, .. } => {
                println!("Resource: {uri}\n{text}")
            }
            ResourceContents::BlobResourceContents { .. } => {
                return Err("Expected text; received binary resource".into());
            }
            _ => {
                return Err("Encountered unexpected resource content varaint.".into());
            }
        }
    }

    Ok(())
}
