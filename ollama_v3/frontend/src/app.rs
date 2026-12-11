// Application state for the Ratzilla frontend (no I/O). Ported from ollama_v2's
// app.rs, but with a local Message type: ollama-rs cannot compile to WASM, so
// the browser side does not depend on it. The backend converts these to real
// ollama-rs messages.
use serde::Serialize;

#[derive(Clone, Copy, PartialEq)]
pub enum Role {
    User,
    Assistant,
    // Not constructed by the UI, but kept for symmetry with the backend roles.
    #[allow(dead_code)]
    System,
}

impl Role {
    pub fn as_str(self) -> &'static str {
        match self {
            Role::User => "user",
            Role::Assistant => "assistant",
            Role::System => "system",
        }
    }
}

#[derive(Clone)]
pub struct Message {
    pub role: Role,
    pub content: String,
}

impl Message {
    pub fn user(c: impl Into<String>) -> Self {
        Self { role: Role::User, content: c.into() }
    }
    pub fn assistant(c: impl Into<String>) -> Self {
        Self { role: Role::Assistant, content: c.into() }
    }
}

/// A message as sent to the backend (JSON body of POST /api/chat).
#[derive(Clone, Serialize)]
pub struct WireMsg {
    pub role: String,
    pub content: String,
}

pub struct App {
    /// Conversation so far; the last item is the reply being streamed.
    pub history: Vec<Message>,
    /// Text currently typed in the prompt box.
    pub input: String,
    /// Names of the models installed in Ollama (from the backend).
    pub models: Vec<String>,
    /// Index into `models` of the selected model.
    pub model: Option<usize>,
    /// Highlighted row of the model picker; `None` when it is closed.
    pub picker: Option<usize>,
    /// True while a reply is being generated.
    pub busy: bool,
    /// Short message shown in the footer.
    pub status: String,
    /// Lines scrolled up from the bottom of the chat (0 = follow the end).
    pub scroll: u16,
}

impl App {
    pub fn new() -> Self {
        Self {
            history: vec![],
            input: String::new(),
            models: vec![],
            model: None,
            picker: None,
            busy: false,
            status: "carregando modelos...".into(),
            scroll: 0,
        }
    }

    pub fn model_name(&self) -> &str {
        self.model.map_or("(nenhum)", |i| self.models[i].as_str())
    }

    pub fn set_models(&mut self, models: Vec<String>) {
        self.model = if models.is_empty() { None } else { Some(0) };
        self.status = if models.is_empty() { "nenhum modelo".into() } else { "pronto".into() };
        self.models = models;
    }

    /// Moves the typed text into the history and opens an empty assistant reply.
    /// Returns the messages to send, or `None` if there is nothing to send.
    pub fn submit(&mut self) -> Option<Vec<WireMsg>> {
        let text = self.input.trim().to_string();
        if text.is_empty() || self.busy || self.model.is_none() {
            return None;
        }

        self.input.clear();
        self.history.push(Message::user(text));
        // Snapshot the real messages before the empty reply is added.
        let req: Vec<WireMsg> = self
            .history
            .iter()
            .map(|m| WireMsg { role: m.role.as_str().to_string(), content: m.content.clone() })
            .collect();
        self.history.push(Message::assistant(String::new()));
        self.busy = true;
        self.scroll = 0;
        self.status = "gerando...".into();
        Some(req)
    }

    /// Appends a streamed token to the assistant reply being built.
    pub fn push_token(&mut self, tok: &str) {
        if !self.busy {
            return;
        }
        if let Some(m) = self.history.last_mut().filter(|m| m.role == Role::Assistant) {
            m.content.push_str(tok);
        }
    }

    /// Ends generation; an empty reply is dropped so it is not resent.
    pub fn finish(&mut self, err: Option<String>) {
        if self
            .history
            .last()
            .is_some_and(|m| m.role == Role::Assistant && m.content.is_empty())
        {
            self.history.pop();
        }
        self.busy = false;
        self.status = err.unwrap_or_else(|| "pronto".into());
    }

    pub fn move_picker(&mut self, delta: isize) {
        if let Some(i) = self.picker {
            let n = self.models.len() as isize;
            self.picker = Some((i as isize + delta).rem_euclid(n.max(1)) as usize);
        }
    }
}
