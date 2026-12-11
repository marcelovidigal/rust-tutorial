# Ollama Chat (web) — v4

A web chat client for [Ollama](https://ollama.com). A Rust [axum](https://github.com/tokio-rs/axum)
server serves a small HTML/JS page and streams replies token by token over
Server-Sent Events (SSE). This is the web port of the terminal app in `../ollama_v2`.

## Architecture

```
Browser (static/)  ──HTTP + SSE──▶  axum server (src/main.rs)  ──ollama-rs──▶  Ollama
```

- The browser holds the conversation and resends the full history each turn, so
  the server keeps no per-user state.
- Routes: `GET /` (page), `GET /api/models`, `POST /api/chat` (SSE token stream).
- `OLLAMA_HOST` selects the Ollama engine (default `http://127.0.0.1:11434`).

## Run locally (Ollama on the host)

Requires Rust (edition 2024) and Ollama running with at least one model:

```
ollama pull llama3.2
cargo run
# open http://localhost:8080
```

## Run with Docker Compose (self-contained Ollama)

No local Ollama or Rust needed — the stack includes its own Ollama engine on a
private network (not exposed to the host). A one-shot `model-init` pulls a model
on first run.

```
docker compose up --build
# open http://localhost:8080
```

Pick a different model to pull:

```
OLLAMA_MODEL=qwen2.5 docker compose up --build
```

Only the web app is published (`:8080`); the `ollama` service is reachable only
from inside the compose network at `http://ollama:11434`. Pulled models persist
in the `ollama` named volume.

## Project layout

```
src/main.rs        axum server: routes, SSE streaming, Ollama client
static/index.html  page shell
static/style.css   styling
static/app.js      model list, send, SSE parsing, streaming render
Dockerfile         multi-stage build (Rust builder -> slim runtime)
docker-compose.yml app + internal ollama + one-shot model pull
```

## Keys

| Key | Action |
|---|---|
| Enter | Send message |
| Shift+Enter | Newline in the input |
| Stop button | Cancel the reply being generated |
