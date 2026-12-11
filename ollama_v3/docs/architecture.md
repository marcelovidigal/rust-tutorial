# Architecture

## Overview

ollama_v3 is the web port of the terminal app in `../ollama_v2`, keeping the
ratatui look by running it **in the browser** with [Ratzilla](https://github.com/orhun/ratzilla)
(ratatui compiled to WebAssembly). Because `ollama-rs` cannot run in a browser
(it needs TCP sockets, which WASM lacks), the app is split in two: a WASM
frontend that renders the UI, and a native backend that talks to Ollama.

```
 Browser (WASM / Ratzilla)                 Backend (axum)              Ollama
 ┌───────────────────────┐   HTTP + SSE   ┌──────────────────┐  ollama-rs  ┌──────┐
 │ app (state)           │ ─────────────► │ GET /api/models  │ ──────────► │      │
 │ ui  (ratatui widgets) │ ◄───────────── │ POST /api/chat    │ ◄────────── │      │
 │ net (fetch + SSE)     │   tokens       │ serves dist/      │  stream     └──────┘
 └───────────────────────┘                └──────────────────┘
```

## Layout

| Path | Responsibility |
|---|---|
| `frontend/src/app.rs` | `App` state and operations. No I/O, no rendering |
| `frontend/src/ui.rs` | `draw(frame, &App)`. Read-only ratatui widgets (via `ratzilla::ratatui`) |
| `frontend/src/net.rs` | `fetch` the model list and stream the reply (SSE parsing) |
| `frontend/src/main.rs` | Ratzilla setup: state, key events, `draw_web` render loop |
| `frontend/index.html` | trunk entry point (`data-trunk rel="rust"`) |
| `backend/src/main.rs` | axum server: `/api/models`, `/api/chat` (SSE), serves `dist/` |

## Data flow

1. On load, `main.rs` spawns `net::load_models`, which calls `GET /api/models`
   and fills `App::models`.
2. A keypress goes through `handle_key`, mirroring v2: global shortcuts
   (Ctrl+O), then the picker, then chat keys.
3. On Enter, `App::submit` adds the user message and an empty assistant message
   and returns the wire messages. `net::run_chat` POSTs them to `/api/chat`.
4. The backend streams the reply as SSE `token` events; `net::stream_chat`
   reads the fetch body as a byte stream, parses the blocks, and calls
   `App::push_token` for each token.
5. `draw_web` re-renders from `App` every animation frame, so the growing reply
   appears without any explicit redraw calls.

## Key decisions

- **Keep ratatui, move it to the browser.** Ratzilla renders the same widgets to
  the DOM, so `ui.rs` is a near-copy of v2's — the terminal look is preserved.
- **Backend is required.** `ollama-rs` (reqwest/tokio) cannot target
  `wasm32-unknown-unknown`, so all Ollama I/O lives in the native backend; the
  browser only speaks HTTP/SSE to it.
- **Stateless backend.** The browser holds the conversation and resends it each
  turn, matching v2's behaviour; the server keeps no per-user state.
- **Shared interior mutability.** State is `Rc<RefCell<App>>`; key handlers
  mutate it and `draw_web` reads it. Borrows are kept short and never held across
  an `await` in async fetch code.
- **Streaming over SSE.** Token text is JSON-encoded per event so inner newlines
  do not break SSE framing; the frontend decodes each with `serde_json`.
- **Host-first Ollama.** `connect_ollama` probes `OLLAMA_HOSTS` in order (host
  machine first, containerized Ollama second) and uses the first that answers.

## Dependencies

| Crate | Use |
|---|---|
| `ratzilla` | Run ratatui in the browser (DOM backend, key events, render loop) |
| `gloo-net` | `fetch` wrapper for the model list and chat request |
| `wasm-streams` | Read the streaming fetch body as a Rust `Stream` |
| `wasm-bindgen-futures` | `spawn_local` for async work from key handlers |
| `axum` / `tower-http` | Backend routes and static `dist/` serving |
| `ollama-rs` | Ollama HTTP client with streaming (backend only) |
| `tokio` | Backend async runtime |

## Known weaknesses

- Inherits v2's: a cancelled/errored turn leaves the user message unanswered;
  chat scroll height is estimated from character width.
- The prompt is a single wrapped line with a caret (no real cursor movement),
  simpler than v2's multi-row editor.
- Cancel (Esc) stops consuming the stream on the client but does not abort the
  backend request; the backend finishes generating in the background.
- No TLS between browser and backend (serve behind a proxy if exposed).
