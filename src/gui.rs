use std::{
    cmp::{max, min},
    error::Error,
    time::Duration,
};

use cli_clipboard::{ClipboardContext, ClipboardProvider};
use color_eyre::{eyre::Result, owo_colors::OwoColorize};
use ratatui::{
    crossterm::event::{self, poll, Event, KeyEvent, KeyModifiers},
    layout::{
        Constraint::{self, Fill, Percentage},
        Layout,
    },
    style::{Color, Modifier, Style, Stylize},
    text::{self, Span},
    widgets::{
        Block, BorderType, Borders, List, ListItem, Paragraph, Scrollbar, ScrollbarOrientation,
        ScrollbarState, StatefulWidget, Widget,
    },
    DefaultTerminal, Frame,
};
use tui_textarea::TextArea;

use crate::{
    gpgme_backend::{clear_sign, decrypt, encrypt, verify},
    AppConfig, AppState, Focus, Message, MessageType,
};

pub fn gui_run(
    mut terminal: DefaultTerminal,
    mut app_state: AppState,
    mut app_config: AppConfig,
) -> Result<()> {
    loop {
        //Rendering
        terminal.draw(|frame| render(frame, &mut app_state))?;

        // Input handling
        // Poll duration = Message timeout duration
        if poll(Duration::from_secs(2))? {
            if let Event::Key(key) = event::read()? {
                match app_state.current_focus {
                    Focus::Main => {
                        if handle_key_main(key, &mut app_state, &mut app_config) {
                            break;
                        }
                    }
                    Focus::TextArea => {
                        if handle_key_text_field(key, &mut app_state, &mut app_config) {
                            app_state.current_focus = Focus::Main;
                        }
                    }
                    Focus::KeySelection => {
                        if handle_key_selection(key, &mut app_state, &mut app_config) {
                            app_state.current_focus = Focus::Main;
                        }
                    }
                }
            }
        }
    }
    Ok(())
}

fn handle_key_main(key: KeyEvent, app_state: &mut AppState, app_config: &mut AppConfig) -> bool {
    match key.code {
        event::KeyCode::Esc => {
            return true;
        }
        event::KeyCode::Char(c) => match c {
            // focus text area
            't' => app_state.current_focus = Focus::TextArea,
            // decrypt
            'd' => match decrypt(app_state, app_config) {
                Ok(_) => {
                    app_state.msg = Message::success_from("Successfully decrypted message.");
                }
                Err(e) => {
                    app_state.msg =
                        Message::error_from("Couldn't decrypt message", Some(e.to_string()));
                }
            },
            // verify
            'v' => match verify(app_state, app_config) {
                Ok(_) => {
                    app_state.msg = Message::success_from("Successfully verified message.");
                }
                Err(e) => {
                    app_state.msg =
                        Message::error_from("Couldn't verify message", Some(e.to_string()));
                }
            },
            // encrypt
            'e' => {
                app_state.current_focus = Focus::KeySelection;
            }
            's' => match clear_sign(app_state, app_config) {
                Ok(_) => {
                    app_state.msg = Message::success_from("Successfully signed message.");
                }
                Err(e) => {
                    app_state.msg =
                        Message::error_from("Couldn't sign message", Some(e.to_string()));
                }
            },
            _ => {}
        },
        _ => {}
    }
    false
}

fn handle_key_text_field(
    key: KeyEvent,
    app_state: &mut AppState,
    app_config: &mut AppConfig,
) -> bool {
    match key.code {
        event::KeyCode::Esc => {
            return true;
        }
        event::KeyCode::Char(c) => {
            if key.modifiers.contains(KeyModifiers::CONTROL) {
                match c {
                    'c' => match copy_to_clipboard(app_state, app_config) {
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
                    'v' => match paste_from_clipboard(app_state, app_config) {
                        Ok(_) => {}
                        Err(e) => {
                            app_state.msg = Message::error_from(
                                "Couldn't paste from clipboard",
                                Some(e.to_string()),
                            );
                        }
                    },
                    'd' => {
                        app_state.text_area = TextArea::default();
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

fn copy_to_clipboard(
    app_state: &mut AppState,
    app_config: &mut AppConfig,
) -> Result<(), Box<dyn Error>> {
    app_config
        .clipboard_ctx
        .set_contents(app_state.text_area.lines().join("\n"))?;
    Ok(())
}

fn paste_from_clipboard(
    app_state: &mut AppState,
    app_config: &mut AppConfig,
) -> Result<(), Box<dyn Error>> {
    let content = app_config.clipboard_ctx.get_contents()?;
    app_state.text_area.insert_str(content);
    Ok(())
}

fn handle_key_selection(
    key: KeyEvent,
    app_state: &mut AppState,
    app_config: &mut AppConfig,
) -> bool {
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
                if let Some(key) = app_state.secret_key_list.get_mut(index) {
                    key.selected = !key.selected;
                }
            }
        }
        event::KeyCode::Char('f') => {
            // This wouldn't be enough if app were to support message signing, but OK for now
            if app_state.get_selected_secret_keys().len() < 1 {
                app_state.msg = Message::error_from("Select at least 1 secret key!", None);
                return false;
            }

            match encrypt(app_state, app_config) {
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
                "t - focus terminal, esc - exit application | d - decrypt, v - verify, e - encrypt, s - clearsign",
            );
        }
        Focus::TextArea => {
            text_area_border_color = Color::Yellow;
            info_text = String::from("esc - back to main | Ctrl + c - copy, v - paste, d - delete");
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

    let [text_area, scrollbar_area] = Layout::horizontal([Percentage(98), Fill(1)])
        .margin(1)
        .areas(text_field_area);

    // Render text area
    Block::bordered()
        .border_type(BorderType::Rounded)
        .borders(Borders::ALL)
        .border_style(text_area_border_color)
        .render(text_field_area, frame.buffer_mut());

    app_state.text_area.render(text_area, frame.buffer_mut());

    // Render scrollbar
    let scrollbar = Scrollbar::new(ScrollbarOrientation::VerticalRight)
        .begin_symbol(Some("↑"))
        .end_symbol(Some("↓"))
        .style(Color::Gray);

    let x: u16 = text_area.height;
    let mut scrollbar_state = ScrollbarState::new(
        app_state
            .text_area
            .lines()
            .len()
            .checked_sub(usize::from(x))
            .unwrap_or(0),
    )
    .position(
        app_state
            .text_area
            .cursor()
            .0
            .checked_sub(usize::from(x))
            .unwrap_or(0),
    );

    frame.render_stateful_widget(scrollbar, scrollbar_area, &mut scrollbar_state);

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
        let secret_keys = &app_state.secret_key_list;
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
