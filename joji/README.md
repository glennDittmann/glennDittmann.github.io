# Joji — Portfolio chatbot

A learning project for Rust, the Model Context Protocol (MCP), and LLM integration.
The goal is a chatbot for my personal website that answers questions using curated,
public profile information.

## Current scope: MCP server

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

This phase runs independently of Astro, Axum and Ollama.

## Prerequisites

- Rust and Cargo with support for edition 2024.
- Vite+ with `vpx` available on your PATH.
- Network access for the initial Cargo dependency and MCP Inspector downloads.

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

## Development checks

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --workspace
cargo build -p mcp-server
vpx ./scripts/smoke-about.ts
```

There are currently no Rust unit tests. The Inspector script is an external smoke
test and is run separately from `cargo test`. Its exact-content assertion covers
`about`; the other three documents have been checked manually.

Commit `Cargo.lock` to preserve resolved dependency versions. Keep generated
`target/` directories out of Git.

## Workspace and next steps

```text
joji/
├── Cargo.toml              # Workspace definition
├── Cargo.lock
├── mcp-server/
│   ├── Cargo.toml
│   ├── src/main.rs
│   └── resources/
└── scripts/
    └── smoke-about.ts
```

The planned second workspace package, `chat-api`, will use Axum to handle browser
requests. It will act as the MCP host, launching this server as a private child
process, reading its resources, and passing their contents to an LLM. Ollama is
already available locally; its Rust integration is still to be built.

A React chat island in the existing Astro website will follow. HTTP backend
integration, public deployment and production usage limits are later phases.
