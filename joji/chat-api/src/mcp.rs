use std::path::Path;

use rmcp::model::{ReadResourceRequestParams, ReadResourceResult, ResourceContents};
use rmcp::{ServiceExt, transport::TokioChildProcess};
use tokio::process::Command;

const EXPECTED_NUM_RESOURCE_CONTENT_ITEMS: usize = 1;

const PROFILE_URIS: &[&str] = &[
    "profile://about",
    "profile://experience",
    "profile://projects",
    "profile://skills",
];

pub async fn read_profile_context(
    server_path: &Path,
) -> Result<String, Box<dyn std::error::Error>> {
    let transport = TokioChildProcess::new(Command::new(server_path))?;

    let client = ().serve(transport).await?;

    println!("Connected MCP server: {:#?}", client.peer_info());

    let read_result: Result<Vec<String>, Box<dyn std::error::Error>> = async {
        let mut sections = Vec::new();

        for &uri in PROFILE_URIS {
            let resource = client
                .read_resource(ReadResourceRequestParams::new(uri))
                .await?;

            let markdown = extract_markdown(resource, uri)?;

            sections.push(format!("## Source: {uri}\n\n{markdown}"));
        }

        Ok(sections)
    }
    .await;

    let shutdown_result = client.cancel().await;

    let sections = read_result?;
    shutdown_result?;

    Ok(sections.join("\n\n"))
}

fn extract_markdown(
    resource: ReadResourceResult,
    expected_uri: &str,
) -> Result<String, Box<dyn std::error::Error>> {
    let num_contents = resource.contents.len();
    if num_contents != EXPECTED_NUM_RESOURCE_CONTENT_ITEMS {
        return Err(format!(
            "Expected exactly one resource content item. Received: {num_contents}."
        )
        .into());
    }

    let content = resource
        .contents
        .into_iter()
        .next()
        .ok_or("The resouce has no contents.")?;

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

            if uri != expected_uri {
                return Err(format!("Expected {expected_uri}. Received: {uri}").into());
            }

            Ok(text)
        }
        ResourceContents::BlobResourceContents { .. } => {
            Err("Expected text; received binary resource".into())
        }
        _ => Err("Encountered unexpected resource content varaint.".into()),
    }
}
