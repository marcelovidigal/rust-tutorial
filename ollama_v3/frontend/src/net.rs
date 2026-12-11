// Networking for the WASM frontend: fetch the model list and stream a reply.
// The backend streams Server-Sent Events; here we read the fetch body as a
// byte stream and parse the `event:`/`data:` blocks by hand.
use crate::app::{App, WireMsg};
use futures_util::StreamExt;
use gloo_net::http::Request;
use serde::Deserialize;
use std::cell::RefCell;
use std::rc::Rc;

#[derive(Deserialize)]
struct ModelsResponse {
    models: Vec<String>,
    #[serde(default)]
    error: Option<String>,
}

#[derive(serde::Serialize)]
struct ChatRequest {
    model: String,
    messages: Vec<WireMsg>,
}

/// Loads the model list into the shared state.
pub async fn load_models(state: Rc<RefCell<App>>) {
    match fetch_models().await {
        Ok(data) => {
            let mut app = state.borrow_mut();
            match data.error {
                Some(err) => app.status = format!("Ollama inacessível: {err}"),
                None => app.set_models(data.models),
            }
        }
        Err(e) => state.borrow_mut().status = format!("backend inacessível: {e}"),
    }
}

async fn fetch_models() -> Result<ModelsResponse, String> {
    let resp = Request::get("/api/models")
        .send()
        .await
        .map_err(|e| e.to_string())?;
    resp.json::<ModelsResponse>().await.map_err(|e| e.to_string())
}

/// Sends the conversation and streams the reply into the shared state.
pub async fn run_chat(state: Rc<RefCell<App>>, model: String, messages: Vec<WireMsg>) {
    let body = ChatRequest { model, messages };
    let err = stream_chat(&state, &body).await.err();
    // Only finish if still busy — Esc may have cancelled meanwhile.
    let mut app = state.borrow_mut();
    if app.busy {
        app.finish(err);
    }
}

async fn stream_chat(state: &Rc<RefCell<App>>, body: &ChatRequest) -> Result<(), String> {
    let resp = Request::post("/api/chat")
        .json(body)
        .map_err(|e| e.to_string())?
        .send()
        .await
        .map_err(|e| e.to_string())?;

    let raw = resp.body().ok_or("resposta sem corpo")?;
    let mut stream = wasm_streams::ReadableStream::from_raw(raw).into_stream();
    let mut buf = String::new();

    while let Some(chunk) = stream.next().await {
        let chunk = chunk.map_err(|_| "erro no stream".to_string())?;
        let bytes = js_sys::Uint8Array::new(&chunk).to_vec();
        buf.push_str(&String::from_utf8_lossy(&bytes));

        // Consume whole SSE blocks (separated by a blank line).
        while let Some(pos) = buf.find("\n\n") {
            let block = buf[..pos].to_string();
            buf.drain(..pos + 2);
            let (event, data) = parse_block(&block);
            match event.as_str() {
                "token" => {
                    if let Ok(tok) = serde_json::from_str::<String>(&data) {
                        let mut app = state.borrow_mut();
                        if !app.busy {
                            return Ok(()); // cancelled
                        }
                        app.push_token(&tok);
                    }
                }
                "error" => return Err(data),
                _ => {}
            }
        }
    }

    Ok(())
}

/// Parses one SSE block into (event, data). Data lines are concatenated.
fn parse_block(block: &str) -> (String, String) {
    let mut event = "message".to_string();
    let mut data = String::new();
    for line in block.lines() {
        if let Some(rest) = line.strip_prefix("event:") {
            event = rest.trim().to_string();
        } else if let Some(rest) = line.strip_prefix("data:") {
            data.push_str(rest.strip_prefix(' ').unwrap_or(rest));
        }
    }
    (event, data)
}
