// Ratzilla entry point: a ratatui UI running in the browser via WebAssembly.
// State lives in Rc<RefCell<App>>; key events mutate it (and kick off async
// fetches), and draw_web re-renders from it every animation frame.
mod app;
mod net;
mod ui;

use app::App;
use ratzilla::event::{KeyCode, KeyEvent};
use ratzilla::ratatui::Terminal;
use ratzilla::{DomBackend, WebRenderer};
use std::cell::RefCell;
use std::rc::Rc;
use wasm_bindgen_futures::spawn_local;

fn main() -> std::io::Result<()> {
    let state = Rc::new(RefCell::new(App::new()));
    let backend = DomBackend::new()?;
    let mut terminal = Terminal::new(backend)?;

    // Fetch the model list without blocking the first render.
    spawn_local(net::load_models(state.clone()));

    terminal.on_key_event({
        let state = state.clone();
        move |key| handle_key(&state, key)
    })?;

    terminal.draw_web({
        let state = state.clone();
        move |f| ui::draw(f, &state.borrow())
    });

    Ok(())
}

/// Mirrors ollama_v2's key handling: global shortcuts, then the picker, then
/// the chat keys. Modifiers come from the `ctrl`/`alt` fields of `KeyEvent`.
fn handle_key(state: &Rc<RefCell<App>>, key: KeyEvent) {
    let (busy, picker_open) = {
        let a = state.borrow();
        (a.busy, a.picker.is_some())
    };

    // F2 opens the model picker (blocked while generating). Not Ctrl+O: that
    // is the browser's own "Open File" shortcut, and would fire alongside it.
    if key.code == KeyCode::F(2) {
        if !busy {
            let mut a = state.borrow_mut();
            a.picker = a.model.or(Some(0)).filter(|_| !a.models.is_empty());
        }
        return;
    }

    if picker_open {
        let mut a = state.borrow_mut();
        match key.code {
            KeyCode::Up => a.move_picker(-1),
            KeyCode::Down => a.move_picker(1),
            KeyCode::Enter => a.model = a.picker.take(),
            KeyCode::Esc => a.picker = None,
            _ => {}
        }
        return;
    }

    match key.code {
        KeyCode::Enter => {
            let submitted = state.borrow_mut().submit();
            if let Some(messages) = submitted {
                let model = state.borrow().model_name().to_string();
                spawn_local(net::run_chat(state.clone(), model, messages));
            }
        }
        KeyCode::Esc => {
            let mut a = state.borrow_mut();
            if a.busy {
                a.finish(Some("cancelado".into()));
            }
        }
        KeyCode::Up => {
            let mut a = state.borrow_mut();
            a.scroll = a.scroll.saturating_add(1);
        }
        KeyCode::Down => {
            let mut a = state.borrow_mut();
            a.scroll = a.scroll.saturating_sub(1);
        }
        KeyCode::Backspace => {
            state.borrow_mut().input.pop();
        }
        KeyCode::Char(c) => {
            if !key.ctrl && !key.alt {
                state.borrow_mut().input.push(c);
            }
        }
        _ => {}
    }
}
