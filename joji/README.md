# Joji — Portfolio chatbot

A learning project for Rust, the Model Context Protocol (MCP), and LLM integration.
The goal is a chatbot for my personal website that answers questions using curated,
public profile information.

## Current scope

The workspace contains two separate executables: an MCP resource server and a
terminal LLM client. They work independently; connecting them is the next step.

### MCP server

The Rust server uses the official MCP SDK, `rmcp`, and Tokio. It exposes Markdown
documents through `resources/list` and `resources/read` over stdio.

| Resource URI           | Source file                          |
| ---------------------- | ------------------------------------ |
| `profile://about`      | `mcp-server/resources/about.md`      |
| `profile://experience` | `mcp-server/resources/experience.md` |
| `profile://skills`     | `mcp-server/resources/skills.md`     |
| `profile://projects`   | `mcp-server/resources/projects.md`   |

All resources use `text/markdown`. Unknown URIs return an MCP error. One fixed
catalog supplies both listing and reading, so callers can only access the documents
registered there. Unavailable profile information is represented by placeholders.

The MCP server and its smoke test run independently of Astro, Axum and Ollama.

## Prerequisites

- Rust and Cargo with support for edition 2024.
- Vite+ with `vpx` available on your PATH.
- Network access for the initial Cargo dependency and MCP Inspector downloads.
- For the LLM client: a running local Ollama service with `qwen3:4b` available.

The commands below assume a Linux environment and that your terminal is in `joji/`.
From the website repository root, run `cd joji` first.

## Build and smoke test

```bash
cargo build -p mcp-server
vpx ./scripts/smoke-about.ts
```

The script launches the compiled server through MCP Inspector CLI, pinned to
version `2.18.0`. It checks that:

- Reading `profile://about` succeeds and returns exactly one content item.
- The URI and MIME type are correct.
- The returned text exactly matches `about.md`, including newlines.
- Reading an unknown URI fails with the expected error message.

Assertions fail the script if these expectations are not met. Each Inspector
process has a 30-second timeout. The script does not build the server for you.

The executable and Markdown paths are resolved relative to the script. You can
also run the test from the website repository root:

```bash
vpx ./joji/scripts/smoke-about.ts
```

## Explore with MCP Inspector

Inspect the server identity and capabilities:

```bash
vpx @modelcontextprotocol/inspector@2.18.0 --cli ./target/debug/mcp-server \
  --method initialize
```

List the available documents:

```bash
vpx @modelcontextprotocol/inspector@2.18.0 --cli ./target/debug/mcp-server \
  --method resources/list
```

Read a document:

```bash
vpx @modelcontextprotocol/inspector@2.18.0 --cli ./target/debug/mcp-server \
  --method resources/read --uri profile://about
```

Initialization reports capabilities, not the document catalog. Use
`resources/list` to see the individual resources.

Inspector starts the server and communicates through stdin and stdout; no separate
server startup is needed. Running the binary directly waits for an MCP client.
Diagnostics go to stderr because stdout is reserved for MCP messages.

## Editing profile content

Edit the Markdown files in `mcp-server/resources/`. Only include information intended
for public sharing.

The server embeds these files at compile time using `include_str!`. Rebuild after
editing them, then rerun the smoke test. Embedding keeps document access independent
of the server's runtime working directory.

## Local LLM client

`chat-api` currently sends one fixed greeting request to Ollama and prints the
answer. Despite its name, it is not an HTTP server yet and does not read profile
resources from the MCP server.

With Ollama running and `qwen3:4b` installed, run from `joji/`:

```bash
cargo run -p chat-api
```

The client uses Reqwest and Tokio to call the OpenAI-compatible
`/v1/chat/completions` endpoint. Serde structs define the request and deserialize
the response. It requests a non-streaming response and prints the answer content,
not the surrounding JSON or reasoning field. Model loading and generation can
take time; omitting the reasoning field from output does not disable its generation.

### Configuration

| Environment variable | Default                     | Purpose                                                    |
| -------------------- | --------------------------- | ---------------------------------------------------------- |
| `LLM_BASE_URL`       | `http://localhost:11434/v1` | Provider base URL; the client appends `/chat/completions`. |
| `LLM_MODEL`          | `qwen3:4b`                  | Model used for the request.                                |
| `LLM_API_KEY`        | Unset                       | Optional key sent as a Bearer authorization header.        |

Override values through your shell:

```bash
LLM_MODEL=qwen3:4b LLM_BASE_URL=http://localhost:11434/v1/ cargo run -p chat-api
```

A trailing slash on the base URL is supported. Configuration validation rejects
blank model names, invalid URLs, non-HTTP(S) URLs, and URLs containing query strings
or fragments. An unset API key is allowed; an explicitly configured blank key is
rejected. Leave the key unset for local Ollama and keep actual credentials out of Git.

[.env.example](.env.example) documents the available variables. The application
reads the process environment with `std::env::var`; it does **not** automatically
load `.env` or `.env.example` files.

### Errors and local checks

The HTTP client has a 120-second request timeout. Connection failures and timeouts
have distinct messages. For unsuccessful HTTP responses, the terminal error includes
the status and provider response body. These diagnostics are for local development;
a future browser endpoint will need controlled public errors.

Try a missing model to inspect a provider error:

```bash
LLM_MODEL=joji-model-does-not-exist cargo run -p chat-api
```

Try an unused local port to inspect a connection failure:

```bash
LLM_BASE_URL=http://127.0.0.1:1/v1 cargo run -p chat-api
```

Response handling also rejects an empty choices list and missing, null, empty or
whitespace-only answer content.

## Development checks

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --workspace
cargo build -p mcp-server
vpx ./scripts/smoke-about.ts
```

`chat-api` currently has 11 Rust unit tests covering answer extraction,
configuration validation and endpoint construction. They run without Ollama or
network access. There are no Rust unit tests in `mcp-server` yet.

The Inspector script is an external smoke test and is run separately from
`cargo test`. Its exact-content assertion covers `about`; the other three
documents have been checked manually.

Commit `Cargo.lock` to preserve resolved dependency versions. Keep generated
`target/` directories out of Git.

## Workspace and next steps

```text
joji/
├── Cargo.toml              # Workspace definition
├── Cargo.lock
├── .env.example
├── chat-api/
│   ├── Cargo.toml
│   └── src/
│       ├── main.rs
│       └── config.rs
├── mcp-server/
│   ├── Cargo.toml
│   ├── src/main.rs
│   └── resources/
└── scripts/
    └── smoke-about.ts
```

Next, `chat-api` will act as the MCP host, launching `mcp-server` as a private child
process, reading its resources, and passing their contents to the LLM. It will
later use Axum to handle browser requests.

A React chat island in the existing Astro website will follow. HTTP backend
integration, public deployment and production usage limits are later phases.
