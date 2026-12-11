// Rendering with ratatui (via ratzilla). Read-only: turns `App` into widgets.
// Ported from ollama_v2's ui.rs; the prompt is simplified (a caret instead of a
// real terminal cursor, which the browser backend does not place).
use crate::app::{App, Role};
use ratzilla::ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::{Color, Modifier, Style, Stylize},
    text::{Line, Span},
    widgets::{Block, BorderType, Clear, List, ListItem, ListState, Paragraph, Wrap},
};

pub const NAME: &str = "Ollama Chat";
const ACCENT: Color = Color::Rgb(217, 119, 87);

/// Draws one frame: header, chat, prompt, footer, and the picker on top.
pub fn draw(f: &mut Frame, app: &App) {
    let [head, body, input, foot] = Layout::vertical([
        Constraint::Length(3),
        Constraint::Min(3),
        Constraint::Length(3),
        Constraint::Length(1),
    ])
    .areas(f.area());

    header(f, head, app);
    messages(f, body, app);
    prompt(f, input, app);
    f.render_widget(
        Line::from(vec![
            Span::raw(format!(" {} ", app.status)).fg(ACCENT),
            "│ Enter enviar · Ctrl+O modelo · ↑↓ rolar · Esc cancelar".dark_gray(),
        ]),
        foot,
    );

    if app.picker.is_some() {
        picker(f, app);
    }
}

fn header(f: &mut Frame, area: Rect, app: &App) {
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(Style::new().fg(ACCENT));
    let line = Line::from(vec![
        " ◖●◗ ".fg(ACCENT).bold(),
        NAME.bold(),
        "  ·  modelo: ".dark_gray(),
        app.model_name().cyan(),
    ]);
    f.render_widget(Paragraph::new(line).block(block), area);
}

/// The conversation: one tagged block per message, scrolled from the bottom.
fn messages(f: &mut Frame, area: Rect, app: &App) {
    let mut lines: Vec<Line> = vec![];

    for m in &app.history {
        let (tag, color) = match m.role {
            Role::User => ("> ", Color::Cyan),
            _ => ("● ", ACCENT),
        };

        for (i, l) in m
            .content
            .lines()
            .chain(m.content.is_empty().then_some(""))
            .enumerate()
        {
            let prefix = if i == 0 { tag } else { "  " };
            lines.push(Line::from(vec![
                Span::styled(prefix, Style::new().fg(color).add_modifier(Modifier::BOLD)),
                Span::raw(l.to_string()),
            ]));
        }

        lines.push(Line::raw(""));
    }

    if lines.is_empty() {
        lines.push(Line::from("Digite uma mensagem para começar.".dark_gray()));
    }

    // Scroll anchored to the end: estimate wrapped rows, then pick the top row.
    let w = area.width.saturating_sub(1).max(1) as usize;
    let total: usize = lines.iter().map(|l| l.width().max(1).div_ceil(w)).sum();
    let max = total.saturating_sub(area.height as usize) as u16;
    let top = max.saturating_sub(app.scroll.min(max));
    f.render_widget(
        Paragraph::new(lines).wrap(Wrap { trim: false }).scroll((top, 0)),
        area,
    );
}

/// The input box: `"> " + input` with a caret, word-wrapped.
fn prompt(f: &mut Frame, area: Rect, app: &App) {
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(Style::new().dark_gray());
    let text = format!("> {}▏", app.input);
    f.render_widget(
        Paragraph::new(text).block(block).wrap(Wrap { trim: false }),
        area,
    );
}

/// Centered pop-up list for choosing the model (opened with Ctrl+O).
fn picker(f: &mut Frame, app: &App) {
    let area = f.area();
    let h = (app.models.len() as u16 + 2).clamp(3, area.height.saturating_sub(2));
    let w = 44.min(area.width);
    let r = Rect::new(
        area.x + (area.width - w) / 2,
        area.y + (area.height - h) / 2,
        w,
        h,
    );
    let items: Vec<ListItem> = app.models.iter().map(|m| ListItem::new(m.as_str())).collect();
    let list = List::new(items)
        .block(Block::bordered().title(" Modelo ").border_style(Style::new().fg(ACCENT)))
        .highlight_style(Style::new().bg(ACCENT).fg(Color::Black))
        .highlight_symbol("▸ ");
    f.render_widget(Clear, r);
    f.render_stateful_widget(list, r, &mut ListState::default().with_selected(app.picker));
}
