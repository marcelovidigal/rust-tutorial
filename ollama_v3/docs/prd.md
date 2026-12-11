# Product Requirements Document

ollama_v3 is a web version of `ollama_v2` that keeps the ratatui interface by
running it in the browser (Ratzilla / WebAssembly), packaged for Docker.

## Goal

Let a developer chat with a local Ollama model from a browser, with the same
terminal-style UI as v2 and replies streaming in, deployable as a container.

## Users

Developers who want the v2 terminal experience without a terminal — over the
network, or inside a self-contained Docker stack that bundles Ollama.

## Functional requirements

| ID | Requirement | Status |
|---|---|---|
| F1 | List installed models and let the user pick one | Done (Ctrl+O) |
| F2 | Send a message and show the reply streaming in | Done (SSE) |
| F3 | Keep conversation context across turns | Done (in the browser) |
| F4 | Cancel a reply in progress | Partial (client stops; backend keeps generating) |
| F5 | Scroll the conversation | Done (↑ ↓) |
| F6 | Prompt input with a visible caret | Done (single wrapped line) |
| F7 | Show status (loading, generating, ready, errors) | Done |
| F8 | Explain why models could not load | Done |
| F9 | Cancel or error leaves no empty reply in the history | Done |
| F10 | Model cannot be changed while a reply is generating | Done |
| F11 | Preserve the ratatui look in the browser | Done (Ratzilla) |
| F12 | Detect a host Ollama, else use a containerized one | Done (`OLLAMA_HOSTS`) |
| F13 | Run as a Docker Compose stack with its own Ollama | Done |

## Non-functional requirements

- Interface text in Portuguese (matching this project's docs/UX).
- UI stays responsive while a reply streams (async `spawn_local`).
- Only the web app port is exposed; the containerized Ollama is private.
- Backend is stateless; the browser carries the conversation.

## Out of scope (today)

Saving conversations, system prompts, model options (temperature, context size),
markdown rendering, multi-line prompt editing with cursor movement, remote
auth/TLS, tools and agent features. Aborting the backend generation on cancel.

## Candidate next steps

1. Abort the backend request on cancel (carry a cancel token / drop the stream).
2. Multi-line prompt editing with a real caret position.
3. Remember the last used model (localStorage).
4. Markdown rendering of replies.
5. Optional auth + TLS when exposed beyond localhost.

## Deployment requirements

| ID | Requirement | Status |
|---|---|---|
| D1 | Multi-stage Docker build (trunk WASM + native backend → slim runtime) | Done |
| D2 | `docker compose up --build` serves the app on `:8080` | Done |
| D3 | Containerized Ollama is private to the compose network | Done |
| D4 | A one-shot step pulls a model on first run (`OLLAMA_MODEL`) | Done |
| D5 | Independent from v4 (its own Ollama container) | Done |

## Success criteria

A user can `docker compose up --build`, open the browser, pick a model, hold a
multi-turn conversation with streaming replies in the ratatui UI, and cancel a
long reply — using the host's Ollama if present, otherwise the bundled one.
