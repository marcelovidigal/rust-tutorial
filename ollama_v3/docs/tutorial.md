# Tutorial

How ollama_v3 is built: a ratatui UI running in the browser (Ratzilla/WASM),
backed by a small axum server that talks to Ollama. If you have read v2's
tutorial, most of the UI code will look familiar — the difference is where it
runs and how it reaches Ollama.

## The two halves

- **backend/** — a native binary (axum + `ollama-rs`). It exposes `/api/models`
  and `/api/chat` (SSE) and serves the compiled frontend from `dist/`.
- **frontend/** — a WASM binary (Ratzilla). It renders the ratatui UI and calls
  the backend with `fetch`.

They are separate crates because `ollama-rs` cannot compile to
`wasm32-unknown-unknown` (no TCP sockets in the browser).

## 1. Prerequisites

```
rustup target add wasm32-unknown-unknown
cargo install --locked trunk
# plus Ollama running locally with a model, OR use Docker (see README)
```

## 2. The frontend (Ratzilla)

`main.rs` wires up Ratzilla:

```rust
let state = Rc::new(RefCell::new(App::new()));
let backend = DomBackend::new()?;
let mut terminal = Terminal::new(backend)?;

spawn_local(net::load_models(state.clone()));          // async, non-blocking
terminal.on_key_event({ let s = state.clone(); move |k| handle_key(&s, k) })?;
terminal.draw_web({ let s = state.clone(); move |f| ui::draw(f, &s.borrow()) });
```

- `DomBackend` renders ratatui cells as DOM elements.
- `draw_web` installs a render loop (one draw per animation frame), so changing
  `App` is enough to update the screen — there is no manual redraw.
- State is `Rc<RefCell<App>>` so both the key handler and the render loop share it.

## 3. Keyboard

`KeyEvent` carries `code` plus `ctrl`/`alt`/`shift` booleans. `handle_key`
mirrors v2: Ctrl+O opens the model picker, Enter submits, Esc cancels, arrows
scroll, and printable characters append to the input.

## 4. Streaming replies

On Enter, `App::submit` returns the messages to send, and `net::run_chat` POSTs
them. The reply is read as a byte stream and parsed as SSE:

```rust
let resp = Request::post("/api/chat").json(body)?.send().await?;
let raw = resp.body().ok_or("resposta sem corpo")?;
let mut stream = wasm_streams::ReadableStream::from_raw(raw).into_stream();
while let Some(chunk) = stream.next().await {
    let bytes = js_sys::Uint8Array::new(&chunk?).to_vec();
    buf.push_str(&String::from_utf8_lossy(&bytes));
    // split on "\n\n", read `event:`/`data:`, push tokens into App
}
```

Each `token` event carries a JSON-encoded string, so newlines inside a token
cannot break the SSE framing.

## 5. The backend (axum)

```rust
Router::new()
    .route("/api/models", get(models))
    .route("/api/chat", post(chat))                    // returns Sse<...>
    .fallback_service(ServeDir::new("dist"))           // the WASM app
    .with_state(state);
```

`chat` turns `ollama-rs`'s streaming response into SSE `token` events with
`async_stream::stream!`. `connect_ollama` probes `OLLAMA_HOSTS` in order and
uses the first engine that answers (host first, container second).

## 6. Build and run

Locally (two steps — build the WASM, then run the server that serves it):

```
cd frontend && trunk build --release        # produces frontend/dist
cd ../backend && cp -r ../frontend/dist ./dist && cargo run
# open http://localhost:8080
```

Or let Docker do all of it (recommended): see the README — `docker compose up
--build` builds the WASM with trunk, builds the backend, and bundles Ollama.

## 7. What to try next

- Abort the backend generation when the user presses Esc (today only the client
  stops reading).
- Persist the chosen model in `localStorage`.
- Render markdown in replies.
