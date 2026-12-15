# Joji — Portfolio chatbot

Joji answers questions about Glenn using public profile documents. The React chatbox sends conversation history to Axum at `POST /api/chat`. At startup, Axum launches the Rust MCP server over stdio, reads the documents, and keeps them as context for requests to Ollama. You don't need to start MCP separately.

## Run the chatbot locally

Start with Rust (edition 2024), Vite+ (`vp` and `vpx`), and a running Ollama service. Open two terminals at the **website repository root**.

**1. Backend (Nushell).** For faster local testing, use the smaller model below. Pull it once; on later runs, skip the `ollama pull` line.

```nu
cd joji
ollama pull qwen2.5:0.5b
cargo build -p mcp-server
with-env { LLM_MODEL: "qwen2.5:0.5b" } { cargo run -p chat-api -- --serve }
```

Keep this terminal open. `chat-api` looks for the compiled `mcp-server` beside its own executable. `--serve` starts the HTTP API on `127.0.0.1:3001`; without it, the binary asks one profile question, prints the answer, and exits.

**2. Website (second terminal, still at the repository root).** Install the website dependencies on first setup, then start Astro:

```nu
vp install
vp run dev
```

Open the URL Astro prints, expand the chatbox, and ask **“Where did Glenn study?”** Astro's dev server forwards `/api/chat` to Axum. For a backend-only check, open `http://127.0.0.1:3001/health`.

## Model configuration

| Variable       | Default                     | Purpose                                        |
| -------------- | --------------------------- | ---------------------------------------------- |
| `LLM_MODEL`    | `qwen3:4b`                  | Model name; the quickstart overrides this.     |
| `LLM_BASE_URL` | `http://localhost:11434/v1` | OpenAI-compatible provider base URL.           |
| `LLM_API_KEY`  | Unset                       | Optional bearer token; leave unset for Ollama. |

Set these in the backend process environment. [`.env.example`](.env.example) is a reference, not an automatically loaded configuration file.

## Edit or inspect the profile

The MCP server exposes four `text/markdown` resources:

| Resource               | Source file                          |
| ---------------------- | ------------------------------------ |
| `profile://about`      | `mcp-server/resources/about.md`      |
| `profile://experience` | `mcp-server/resources/experience.md` |
| `profile://skills`     | `mcp-server/resources/skills.md`     |
| `profile://projects`   | `mcp-server/resources/projects.md`   |

Only add information intended for public sharing. The Markdown is embedded at compile time. After editing it, rebuild `mcp-server` and restart `chat-api` to load the new content.

From `joji/`, run the Inspector smoke test without Astro or Ollama:

```nu
cargo build -p mcp-server
vpx ./scripts/smoke-about.ts
```

It checks the URI, MIME type, and exact Markdown returned for `profile://about`, and verifies that an unknown URI fails. To explore manually, use Inspector to list or read resources:

```nu
vpx @modelcontextprotocol/inspector@2.18.0 --cli ./target/debug/mcp-server --method resources/list
vpx @modelcontextprotocol/inspector@2.18.0 --cli ./target/debug/mcp-server --method resources/read --uri profile://about
```

## Rust checks

From `joji/`:

```nu
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```
