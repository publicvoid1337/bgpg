use std::time::{Duration, SystemTime};

use cli_clipboard::{ClipboardContext, ClipboardProvider};
use color_eyre::{eyre::Result, owo_colors::OwoColorize};
use gpgme::{Context, Protocol};
use ratatui::{
    crossterm::event::{self, Event, KeyEvent, KeyModifiers},
    layout::{
        Constraint::{self, Fill, Percentage},
        Layout, Rect,
    },
    style::{Color, Modifier, Style, Stylize},
    symbols::line::VERTICAL,
    text::{Span, ToSpan},
    widgets::{Block, BorderType, Borders, List, ListItem, Paragraph, Widget},
    DefaultTerminal, Frame,
};
use tui_textarea::TextArea;

use crate::{
    gpgme_backend::{decrypt, encrypt, init_secret_keys, verify},
    AppState, Focus, Message, MessageType,
};

pub fn gui_run(mut terminal: DefaultTerminal, mut app_state: AppState) -> Result<()> {
    loop {
        //Rendering
        terminal.draw(|frame| render(frame, &mut app_state))?;

        // Input handling
        if let Event::Key(key) = event::read()? {
            match app_state.current_focus {
                Focus::Main => {
                    if handle_key_main(key, &mut app_state) {
                        break;
                    }
                }
                Focus::TextArea => {
                    if handle_key_text_field(key, &mut app_state) {
                        app_state.current_focus = Focus::Main;
                    }
                }
                Focus::KeySelection => {
                    if handle_key_selection(key, &mut app_state) {
                        app_state.current_focus = Focus::Main;
                    }
                }
            }
        }
    }
    Ok(())
}

fn handle_key_main(key: KeyEvent, app_state: &mut AppState) -> bool {
    match key.code {
        event::KeyCode::Esc => {
            return true;
        }
        event::KeyCode::Char(c) => match c {
            't' => app_state.current_focus = Focus::TextArea,
            'd' => {
                decrypt(app_state);
            }
            'v' => {
                verify(app_state);
            }
            'e' => {
                app_state.current_focus = Focus::KeySelection;
                if let Ok(key_list) = init_secret_keys() {
                    app_state.secret_key_list = Some(key_list);
                }
            }
            _ => {}
        },
        _ => {}
    }
    false
}

fn handle_key_text_field(key: KeyEvent, app_state: &mut AppState) -> bool {
    match key.code {
        event::KeyCode::Esc => {
            return true;
        }
        event::KeyCode::Char(c) => {
            if key.modifiers.contains(KeyModifiers::CONTROL) {
                match c {
                    'c' => {
                        let mut clipboard_ctx = ClipboardContext::new().unwrap();
                        clipboard_ctx.set_contents(app_state.text_area.lines().join("\n"));
                    }
                    'v' => {
                        let mut clipboard_ctx = ClipboardContext::new().unwrap();
                        let content = clipboard_ctx.get_contents().unwrap();
                        app_state.text_area = TextArea::new(
                            content
                                .split("\n")
                                .map(|substr| String::from(substr))
                                .collect(),
                        )
                    }
                    _ => {}
                }
            }
        }
        _ => {}
    }
    app_state.text_area.input(key);
    false
}

fn handle_key_selection(key: KeyEvent, app_state: &mut AppState) -> bool {
    match key.code {
        event::KeyCode::Esc => {
            return true;
        }
        event::KeyCode::Down => {
            app_state.list_state.select_next();
        }
        event::KeyCode::Up => {
            app_state.list_state.select_previous();
        }
        event::KeyCode::Enter => {
            if let Some(index) = app_state.list_state.selected() {
                if let Some(key) = app_state.secret_key_list.as_mut().unwrap().get_mut(index) {
                    key.selected = !key.selected;
                }
            }
        }
        event::KeyCode::Char('f') => {
            if app_state.get_selected_secret_keys().unwrap().len() != 1 {
                app_state.msg = Some(Message::new(
                    "Select exactly 1 secret key!",
                    MessageType::Error,
                ));
                return false;
            }
            encrypt(app_state);
            return true;
        }
        _ => {}
    }
    false
}

fn render(frame: &mut Frame, app_state: &mut AppState) {
    // Custom render configuration depending on current focus
    let text_area_border_color;
    let mut info_text;
    match app_state.current_focus {
        Focus::Main => {
            text_area_border_color = Color::White;
            info_text =
                "t - focus terminal, esc - exit application | d - decrypt, v - verify, e - encrypt";
        }
        Focus::TextArea => {
            text_area_border_color = Color::Yellow;
            info_text = "esc - back to main";
        }
        Focus::KeySelection => {
            text_area_border_color = Color::White;
            info_text = "esc - back to main, f - confirm selection";
        }
    }

    // Application layout
    let [text_field_area, selection_area, info_text_area] =
        Layout::vertical([Percentage(70), Percentage(25), Fill(1)])
            .margin(1)
            .areas(frame.area());

    // rework?
    app_state.text_area_width = text_field_area.width;

    // Render text area
    app_state.text_area.set_block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(text_area_border_color),
    );
    app_state
        .text_area
        .render(text_field_area, frame.buffer_mut());

    // Render selection area
    if app_state.current_focus == Focus::KeySelection {
        let [inner_area] = Layout::vertical([Constraint::Fill(1)])
            .margin(1)
            .areas(selection_area);

        // Render block around keylist
        Block::bordered()
            .border_type(BorderType::Rounded)
            .border_style(Color::Yellow)
            .render(selection_area, frame.buffer_mut());

        // Render key list
        let secret_keys = app_state.secret_key_list.as_ref().unwrap();
        let selection_list = List::new(secret_keys.iter().map(|key| {
            let value = if key.selected {
                Span::styled(
                    key.to_string(),
                    Style::default().add_modifier(Modifier::UNDERLINED),
                )
            } else {
                Span::raw(key.to_string())
            };
            ListItem::new(value)
        }))
        .highlight_symbol("> ");

        frame.render_stateful_widget(selection_list, inner_area, &mut app_state.list_state);
    }

    // Render info text
    let mut info_text_color = Color::White;
    if let Some(msg) = &app_state.msg {
        if msg.is_valid() {
            info_text = msg.msg;
            match msg.msg_type {
                MessageType::Info => info_text_color = Color::Yellow,
                MessageType::Error => info_text_color = Color::LightRed,
            }
        } else {
            app_state.msg = None;
        }
    }
    Paragraph::new(info_text)
        .alignment(ratatui::layout::Alignment::Center)
        .fg(info_text_color)
        .render(info_text_area, frame.buffer_mut());
}
