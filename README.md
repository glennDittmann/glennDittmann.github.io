# Personal website and playground

Here i try things for fun and out of interest.

## Run the local develop

Start the astro local development server: `vp run dev`.

Start running the chat-api server: `cargo run -p chat-api -- --server`.

And with a specific, e.g. faster, ollama model: `with-env { LLM_MODEL: "qwen2.5:0.5b" } { cargo run -p chat-api -- --serve }`.

Note: the given ollama model must first be downloaded with: `ollama pull qwen2.5:0.5b`.
