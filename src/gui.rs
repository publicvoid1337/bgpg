use std::{
    error::Error,
    fmt::format,
    time::{Duration, SystemTime},
};

use cli_clipboard::{ClipboardContext, ClipboardProvider};
use color_eyre::{eyre::Result, owo_colors::OwoColorize};
use gpgme::{Context, Protocol};
use ratatui::{
    crossterm::event::{self, poll, Event, KeyEvent, KeyModifiers},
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
        // Poll duration = Message timeout duration
        if poll(Duration::from_secs(2))? {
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
            'd' => match decrypt(app_state) {
                Ok(_) => {
                    app_state.msg = Message::success_from("Successfully decrypted message.");
                }
                Err(e) => {
                    app_state.msg =
                        Message::error_from("Couldn't decrypt message", Some(e.to_string()));
                }
            },
            'v' => match verify(app_state) {
                Ok(_) => {
                    app_state.msg = Message::success_from("Successfully verified message.");
                }
                Err(e) => {
                    app_state.msg =
                        Message::error_from("Couldn't verify message", Some(e.to_string()));
                }
            },
            'e' => {
                let key_list = match init_secret_keys() {
                    Ok(res) => res,
                    Err(e) => {
                        app_state.msg =
                            Message::error_from("Couldn't load secret keys", Some(e.to_string()));
                        return false;
                    }
                };
                app_state.secret_key_list = Some(key_list);
                app_state.current_focus = Focus::KeySelection;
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
                    'c' => match copy_to_clipboard(app_state) {
                        Ok(_) => {
                            app_state.msg =
                                Message::success_from("Successfully copied to clipboard.");
                        }
                        Err(e) => {
                            app_state.msg = Message::error_from(
                                "Couldn't copy to clipboard",
                                Some(e.to_string()),
                            );
                        }
                    },
                    'v' => match paste_from_clipboard(app_state) {
                        Ok(_) => {}
                        Err(e) => {
                            app_state.msg = Message::error_from(
                                "Couldn't paste from clipboard",
                                Some(e.to_string()),
                            );
                        }
                    },
                    _ => {}
                }
            }
        }
        _ => {}
    }
    app_state.text_area.input(key);
    false
}

//Buggy af
fn copy_to_clipboard(app_state: &mut AppState) -> Result<(), Box<dyn Error>> {
    let mut clipboard_ctx = ClipboardContext::new()?;
    clipboard_ctx.set_contents(app_state.text_area.lines().join("\n"))
}

fn paste_from_clipboard(app_state: &mut AppState) -> Result<(), Box<dyn Error>> {
    let mut clipboard_ctx = ClipboardContext::new()?;
    let content = clipboard_ctx.get_contents()?;
    app_state.text_area = TextArea::new(
        content
            .split("\n")
            .map(|substr| String::from(substr))
            .collect(),
    );
    Ok(())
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
                if let Some(key) = match app_state.secret_key_list.as_mut() {
                    Some(res) => res,
                    None => {
                        // Invalid state: no secret key list in key selection
                        return true;
                    }
                }
                .get_mut(index)
                {
                    key.selected = !key.selected;
                }
            }
        }
        event::KeyCode::Char('f') => {
            // This wouldn't be enough if app were to support message signing, but OK for now
            let keys = match app_state.get_selected_secret_keys() {
                Some(keys) => keys,
                None => {
                    // Invalid state: no secret key list in key selection
                    return true;
                }
            };
            if keys.len() != 1 {
                app_state.msg = Message::error_from("Select exactly 1 secret key!", None);
                return false;
            }

            match encrypt(app_state) {
                Ok(_) => {
                    app_state.msg = Message::success_from("Successfully encrypted message.");
                }
                Err(e) => {
                    app_state.msg =
                        Message::error_from("Couldn't encrypt message", Some(e.to_string()));
                }
            }
            return true;
        }
        _ => {}
    }
    false
}

fn render(frame: &mut Frame, app_state: &mut AppState) {
    // Custom render configuration depending on current focus
    let text_area_border_color;
    let mut info_text: String;
    match app_state.current_focus {
        Focus::Main => {
            text_area_border_color = Color::White;
            info_text = String::from(
                "t - focus terminal, esc - exit application | d - decrypt, v - verify, e - encrypt",
            );
        }
        Focus::TextArea => {
            text_area_border_color = Color::Yellow;
            info_text = String::from("esc - back to main");
        }
        Focus::KeySelection => {
            text_area_border_color = Color::White;
            info_text = String::from("esc - back to main, f - confirm selection");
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
        let secret_keys = match app_state.secret_key_list.as_ref() {
            Some(keys) => keys,
            None => {
                // Invalid state: no secret key list in key selection
                return;
            }
        };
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
    if app_state.msg.is_valid() {
        info_text = app_state.msg.msg.clone();
        match app_state.msg.msg_type {
            MessageType::Success => info_text_color = Color::Green,
            MessageType::Info => info_text_color = Color::Yellow,
            MessageType::Error => info_text_color = Color::LightRed,
        }
    }

    Paragraph::new(info_text)
        .alignment(ratatui::layout::Alignment::Center)
        .fg(info_text_color)
        .render(info_text_area, frame.buffer_mut());
}
