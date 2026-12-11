# Ollama Chat (web, ratatui) — v3 (Ratzilla)

The web port of `../ollama_v2` that **keeps the ratatui interface**, by running
it in the browser with [Ratzilla](https://github.com/orhun/ratzilla) (ratatui
compiled to WebAssembly). A small [axum](https://github.com/tokio-rs/axum)
backend serves the WASM app and talks to Ollama; replies stream token by token.

> Prefer a plain HTML/JS UI instead of the terminal look? See `../ollama_v4`.

## Architecture

```
Browser (WASM / Ratzilla)  ──HTTP + SSE──▶  axum backend  ──ollama-rs──▶  Ollama
```

Two crates, because `ollama-rs` can't run in a browser:

```
frontend/   Ratzilla WASM app (ratatui UI) — built by trunk into dist/
backend/    axum server: /api/models, /api/chat (SSE), serves dist/
docs/       architecture, PRD, tutorial
```

## Run with Docker Compose (recommended — self-contained Ollama)

No local Rust, trunk, or Ollama required. The stack includes its own Ollama
engine on a private network, and the app prefers a **host** Ollama if one is
running, falling back to the containerized one.

```
docker compose up --build
# open http://localhost:8080
```

Pick the model pulled on first run:

```
OLLAMA_MODEL=qwen2.5 docker compose up --build
```

Only the web app is published (`:8080`); the `ollama` service is private to the
compose network. Models persist in the `ollama` named volume. This stack is
independent from v4 (it runs its own Ollama container).

## Run locally (for development)

```
rustup target add wasm32-unknown-unknown
cargo install --locked trunk

# 1) build the WASM frontend
cd frontend && trunk build --release        # -> frontend/dist

# 2) run the backend, serving that dist/
cd ../backend
cp -r ../frontend/dist ./dist                # the server serves ./dist
cargo run                                    # -> http://localhost:8080
```

Requires Ollama running locally with at least one model (`ollama pull llama3.2`),
or set `OLLAMA_HOSTS` to point elsewhere.

## Configuration

| Env var | Meaning | Default |
|---|---|---|
| `OLLAMA_HOSTS` | Comma-separated Ollama URLs, tried in order | `http://127.0.0.1:11434` |
| `OLLAMA_HOST` | Single URL (used if `OLLAMA_HOSTS` is unset) | — |

In Compose, `OLLAMA_HOSTS` is `http://host.docker.internal:11434,http://ollama:11434`
(host first, container fallback).

## Keys

| Key | Action |
|---|---|
| Enter | Send message |
| Ctrl+O | Open the model picker (↑↓ move, Enter select, Esc close) |
| ↑ / ↓ | Scroll the conversation |
| Esc | Cancel the reply being generated (client-side) |

## Documentation

- [Architecture](docs/architecture.md)
- [Product requirements (PRD)](docs/prd.md)
- [Tutorial](docs/tutorial.md)

## Known limitations

The first model is selected on startup; history is not saved; the prompt is a
single wrapped line with a caret (no cursor movement); Esc stops the client but
the backend keeps generating; the whole history is resent every turn.
