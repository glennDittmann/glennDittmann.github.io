use rmcp::model::{Implementation, ServerCapabilities, ServerConfig};
use rmcp::model::{ListResourcesResult, PaginatedRequestParams, Resource};
use rmcp::model::{
    ReadResourceRequestParams, ReadResourceResponse, ReadResourceResult, ResourceContents,
};
use rmcp::service::RequestContext;
use rmcp::{ErrorData, RoleServer};
use rmcp::{ServerHandler, ServiceExt, transport::stdio};

const ABOUT_URI: &str = "profile://about";
const EXPERIENCE_URI: &str = "profile://experience";
const PROJECTS_URI: &str = "profile://projects";
const SKILLS_URI: &str = "profile://skills";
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
        let resources = PROFILE_RESOURCES
            .iter()
            .map(|entry| Resource::new(entry.uri, entry.name).with_mime_type(MIME_TYPE_MARKDOWN))
            .collect();

        Ok(ListResourcesResult::with_all_items(resources))
    }

    async fn read_resource(
        &self,
        request: ReadResourceRequestParams,
        _context: RequestContext<RoleServer>,
    ) -> Result<ReadResourceResponse, ErrorData> {
        let resource = PROFILE_RESOURCES
            .iter()
            .find(|res| res.uri == request.uri)
            .ok_or_else(|| ErrorData::resource_not_found("Unknown profile resource", None))?;

        let content =
            ResourceContents::text(resource.text, resource.uri).with_mime_type(MIME_TYPE_MARKDOWN);

        Ok(ReadResourceResponse::Complete(ReadResourceResult::new(
            vec![content],
        )))
    }
}

struct ProfileResource {
    uri: &'static str,
    name: &'static str,
    text: &'static str,
}

const PROFILE_RESOURCES: &[ProfileResource] = &[
    ProfileResource {
        uri: ABOUT_URI,
        name: "About",
        text: include_str!("../resources/about.md"),
    },
    ProfileResource {
        uri: EXPERIENCE_URI,
        name: "Experience",
        text: include_str!("../resources/experience.md"),
    },
    ProfileResource {
        uri: PROJECTS_URI,
        name: "Projects",
        text: include_str!("../resources/projects.md"),
    },
    ProfileResource {
        uri: SKILLS_URI,
        name: "Skills",
        text: include_str!("../resources/skills.md"),
    },
];

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    eprintln!("Starting asynchronous mcp server...");

    let service = ProfileServer.serve(stdio()).await?;

    service.waiting().await?;

    Ok(())
}
