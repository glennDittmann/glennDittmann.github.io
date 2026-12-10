use std::path::Path;

use rmcp::model::{ReadResourceRequestParams, ResourceContents};
use rmcp::{ServiceExt, transport::TokioChildProcess};
use tokio::process::Command;

const EXPECTED_ABOUT_RESOURCES: usize = 1;

pub async fn read_about(server_path: &Path) -> Result<String, Box<dyn std::error::Error>> {
    let transport = TokioChildProcess::new(Command::new(server_path))?;

    let client = ().serve(transport).await?;

    println!("Connected MCP server: {:#?}", client.peer_info());

    let resource_result = client
        .read_resource(ReadResourceRequestParams::new("profile://about"))
        .await;

    let shutdown_result = client.cancel().await;

    let resource = resource_result?;
    shutdown_result?;

    let num_about_contents = resource.contents.len();
    if num_about_contents != EXPECTED_ABOUT_RESOURCES {
        return Err(format!(
            "Expected exactly one resource content item. Received: {num_about_contents}."
        )
        .into());
    }

    let content = resource
        .contents
        .into_iter()
        .next()
        .ok_or("The about resouce has no contents.")?;

    match content {
        ResourceContents::TextResourceContents {
            uri,
            text,
            mime_type,
            ..
        } => {
            if mime_type.as_deref() != Some("text/markdown") {
                return Err(
                    format!("Expected text/markdown MIME type. Received: {mime_type:?}").into(),
                );
            }

            if uri != "profile://about" {
                return Err(format!("Expected profile://about. Received: {uri}").into());
            }

            Ok(text)
        }
        ResourceContents::BlobResourceContents { .. } => {
            Err("Expected text; received binary resource".into())
        }
        _ => Err("Encountered unexpected resource content varaint.".into()),
    }
}
