// Backend for ollama_v3. Same job as v4's server, but the frontend it serves
// is a Ratzilla (ratatui-in-the-browser) WASM app built by trunk into `dist/`.
//
// Routes:
//   GET  /            -> dist/index.html (the WASM app)
//   GET  /api/models  -> JSON list of installed model names
//   POST /api/chat    -> SSE stream of reply tokens
//
// Ollama location: OLLAMA_HOSTS is a comma-separated priority list (host first,
// containerized fallback second). See connect_ollama.
use async_stream::stream;
use axum::{
    Json, Router,
    extract::State,
    response::sse::{Event, KeepAlive, Sse},
    routing::{get, post},
};
use futures::StreamExt;
use ollama_rs::{
    Ollama,
    generation::chat::{ChatMessage, request::ChatMessageRequest},
};
use serde::{Deserialize, Serialize};
use std::convert::Infallible;
use tower_http::services::ServeDir;

#[derive(Clone)]
struct AppState {
    ollama: Ollama,
}

#[tokio::main]
async fn main() {
    let state = AppState { ollama: connect_ollama().await };

    let app = Router::new()
        .route("/api/models", get(models))
        .route("/api/chat", post(chat))
        .fallback_service(ServeDir::new("dist").append_index_html_on_directories(true))
        .with_state(state);

    let addr = "0.0.0.0:8080";
    let listener = tokio::net::TcpListener::bind(addr).await.expect("bind");
    println!("ollama_v3 backend listening on http://{addr}");
    axum::serve(listener, app).await.expect("serve");
}

/// Picks an Ollama engine by probing candidate hosts in priority order and
/// using the first that answers. `OLLAMA_HOSTS` is a comma-separated list
/// (e.g. the host machine first, then the containerized fallback); if unset we
/// fall back to `OLLAMA_HOST`, then to localhost.
async fn connect_ollama() -> Ollama {
    let candidates: Vec<String> = match std::env::var("OLLAMA_HOSTS") {
        Ok(v) if !v.trim().is_empty() => v
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect(),
        _ => match std::env::var("OLLAMA_HOST") {
            Ok(v) if !v.is_empty() => vec![v],
            _ => vec!["http://127.0.0.1:11434".to_string()],
        },
    };

    for host in &candidates {
        if let Ok(ollama) = Ollama::try_new(host.clone()) {
            match ollama.list_local_models().await {
                Ok(_) => {
                    println!("using Ollama at {host}");
                    return ollama;
                }
                Err(e) => eprintln!("Ollama at {host} unreachable: {e}"),
            }
        }
    }

    eprintln!("no reachable Ollama found; defaulting to {}", candidates[0]);
    Ollama::try_new(candidates[0].clone()).unwrap_or_default()
}

#[derive(Serialize)]
struct ModelsResponse {
    models: Vec<String>,
    error: Option<String>,
}

async fn models(State(st): State<AppState>) -> Json<ModelsResponse> {
    match st.ollama.list_local_models().await {
        Ok(m) => Json(ModelsResponse {
            models: m.into_iter().map(|x| x.name).collect(),
            error: None,
        }),
        Err(e) => Json(ModelsResponse {
            models: vec![],
            error: Some(e.to_string()),
        }),
    }
}

#[derive(Deserialize)]
struct Msg {
    role: String,
    content: String,
}

#[derive(Deserialize)]
struct ChatRequest {
    model: String,
    messages: Vec<Msg>,
}

/// Streams a reply as SSE: one `token` event per chunk (JSON-encoded so inner
/// newlines don't break framing), a final `done`, and `error` on failure.
async fn chat(
    State(st): State<AppState>,
    Json(req): Json<ChatRequest>,
) -> Sse<impl futures::Stream<Item = Result<Event, Infallible>>> {
    let history: Vec<ChatMessage> = req
        .messages
        .into_iter()
        .map(|m| match m.role.as_str() {
            "assistant" => ChatMessage::assistant(m.content),
            "system" => ChatMessage::system(m.content),
            _ => ChatMessage::user(m.content),
        })
        .collect();

    let s = stream! {
        match st.ollama.send_chat_messages_stream(ChatMessageRequest::new(req.model, history)).await {
            Ok(mut stream) => {
                while let Some(r) = stream.next().await {
                    match r {
                        Ok(resp) => {
                            let tok = resp.message.content;
                            if !tok.is_empty() {
                                yield Ok(Event::default().event("token").json_data(&tok).unwrap());
                            }
                        }
                        Err(_) => {
                            yield Ok(Event::default().event("error").data("stream error"));
                            break;
                        }
                    }
                }
            }
            Err(e) => {
                yield Ok(Event::default().event("error").data(format!("error: {e}")));
            }
        }
        yield Ok(Event::default().event("done").data("end"));
    };

    Sse::new(s).keep_alive(KeepAlive::default())
}
