use rmcp::model::{Implementation, ServerCapabilities, ServerConfig};
use rmcp::model::{ListResourcesResult, PaginatedRequestParams, Resource};
use rmcp::model::{
    ReadResourceRequestParams, ReadResourceResponse, ReadResourceResult, ResourceContents,
};
use rmcp::service::RequestContext;
use rmcp::{ErrorData, RoleServer};
use rmcp::{ServerHandler, ServiceExt, transport::stdio};

const ABOUT_URI: &str = "profile://about";
const MIME_TYPE_MARKDOWN: &str = "text/markdown";

struct ProfileServer;

impl ServerHandler for ProfileServer {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_resources().build())
            .with_server_info(Implementation::new("joji", env!("CARGO_PKG_VERSION")))
    }

    async fn list_resources(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> Result<ListResourcesResult, ErrorData> {
        let about_resource = Resource::new(ABOUT_URI, "About").with_mime_type(MIME_TYPE_MARKDOWN);
        let resources = vec![about_resource];

        Ok(ListResourcesResult::with_all_items(resources))
    }

    async fn read_resource(
        &self,
        request: ReadResourceRequestParams,
        _context: RequestContext<RoleServer>,
    ) -> Result<ReadResourceResponse, ErrorData> {
        if request.uri != ABOUT_URI {
            return Err(ErrorData::resource_not_found(
                "Unknown profile resource",
                None,
            ));
        }

        let about = include_str!("../resources/about.md");

        let content =
            ResourceContents::text(about, &request.uri).with_mime_type(MIME_TYPE_MARKDOWN);

        Ok(ReadResourceResponse::Complete(ReadResourceResult::new(
            vec![content],
        )))
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    eprintln!("Starting asynchronous mcp server...");

    let service = ProfileServer.serve(stdio()).await?;

    service.waiting().await?;

    Ok(())
}
