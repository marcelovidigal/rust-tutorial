// Frontend for ollama_v4. Holds the conversation in `history`, fetches the
// model list on load, and streams replies from POST /api/chat (Server-Sent
// Events read manually off the fetch body, since EventSource can't POST).

const chat = document.getElementById("chat");
const form = document.getElementById("form");
const input = document.getElementById("input");
const modelSel = document.getElementById("model");
const statusEl = document.getElementById("status");
const sendBtn = document.getElementById("send");
const stopBtn = document.getElementById("stop");

// Conversation sent to the server on each turn: [{role, content}, ...].
const history = [];
let controller = null; // AbortController for the in-flight reply.

function setStatus(text) {
  statusEl.textContent = text;
}

// Appends a message bubble and returns its content node (for streaming).
function addMessage(role, content) {
  const el = document.createElement("div");
  el.className = `msg ${role}`;
  const roleEl = document.createElement("span");
  roleEl.className = "role";
  roleEl.textContent = role;
  const body = document.createElement("span");
  body.textContent = content;
  el.append(roleEl, body);
  chat.appendChild(el);
  chat.scrollTop = chat.scrollHeight;
  return body;
}

async function loadModels() {
  try {
    const res = await fetch("/api/models");
    const data = await res.json();
    if (data.error) {
      setStatus(`cannot reach Ollama: ${data.error}`);
      return;
    }
    if (!data.models.length) {
      setStatus("no models found — run `ollama pull <model>`");
      return;
    }
    modelSel.innerHTML = "";
    for (const name of data.models) {
      const opt = document.createElement("option");
      opt.value = name;
      opt.textContent = name;
      modelSel.appendChild(opt);
    }
    setStatus("ready");
  } catch (e) {
    setStatus(`error loading models: ${e}`);
  }
}

function setBusy(busy) {
  sendBtn.disabled = busy;
  modelSel.disabled = busy;
  input.disabled = busy;
  stopBtn.hidden = !busy;
}

async function send(text) {
  const model = modelSel.value;
  if (!model) {
    setStatus("no model selected");
    return;
  }

  history.push({ role: "user", content: text });
  addMessage("user", text);

  const replyNode = addMessage("assistant", "");
  let reply = "";
  setBusy(true);
  setStatus("generating…");

  controller = new AbortController();
  try {
    const res = await fetch("/api/chat", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ model, messages: history }),
      signal: controller.signal,
    });

    const reader = res.body.getReader();
    const decoder = new TextDecoder();
    let buf = "";

    // Parse the SSE stream: events are separated by a blank line; each has an
    // `event:` line and a `data:` line.
    while (true) {
      const { value, done } = await reader.read();
      if (done) break;
      buf += decoder.decode(value, { stream: true });

      let sep;
      while ((sep = buf.indexOf("\n\n")) !== -1) {
        const block = buf.slice(0, sep);
        buf = buf.slice(sep + 2);

        let event = "message";
        let data = "";
        for (const line of block.split("\n")) {
          if (line.startsWith("event:")) event = line.slice(6).trim();
          else if (line.startsWith("data:")) data += line.slice(5).trim();
        }

        if (event === "token") {
          reply += JSON.parse(data); // tokens are JSON-encoded strings
          replyNode.textContent = reply;
          chat.scrollTop = chat.scrollHeight;
        } else if (event === "error") {
          setStatus(data);
        }
      }
    }

    if (reply) {
      history.push({ role: "assistant", content: reply });
      setStatus("ready");
    } else {
      // Nothing came back — drop the empty bubble.
      replyNode.parentElement.remove();
    }
  } catch (e) {
    if (e.name === "AbortError") {
      setStatus("cancelled");
      if (reply) history.push({ role: "assistant", content: reply });
    } else {
      setStatus(`error: ${e}`);
      replyNode.parentElement.remove();
    }
  } finally {
    controller = null;
    setBusy(false);
  }
}

form.addEventListener("submit", (e) => {
  e.preventDefault();
  const text = input.value.trim();
  if (!text || sendBtn.disabled) return;
  input.value = "";
  input.style.height = "auto";
  send(text);
});

// Enter sends; Shift+Enter inserts a newline.
input.addEventListener("keydown", (e) => {
  if (e.key === "Enter" && !e.shiftKey) {
    e.preventDefault();
    form.requestSubmit();
  }
});

// Grow the textarea with its content.
input.addEventListener("input", () => {
  input.style.height = "auto";
  input.style.height = Math.min(input.scrollHeight, 160) + "px";
});

stopBtn.addEventListener("click", () => controller?.abort());

loadModels();
