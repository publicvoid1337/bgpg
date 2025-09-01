mod event_handler;
mod gpgme_backend;
mod hooks;
mod rendering;

use core::str;
use std::time::{Duration, SystemTime};

use cli_clipboard::{ClipboardContext, ClipboardProvider};
use color_eyre::eyre::Result;
use gpgme::{Context, Key};
use ratatui::widgets::ListState;
use tui_textarea::TextArea;

use crate::gpgme_backend::{init_secret_keys, SelectionKey};

struct AppState<'a> {
    text_area: TextArea<'a>,
    current_focus: Focus,
    list_state: ListState,
    secret_key_list: Vec<SelectionKey>,
    msg: Message,
}

#[derive(Debug)]
struct Message {
    msg: String,
    msg_type: MessageType,
    time_stamp: SystemTime,
}

#[derive(Debug)]
enum MessageType {
    Success,
    Info,
    Error,
}

impl AppState<'_> {
    fn get_selected_secret_keys(&self) -> Vec<&Key> {
        let mut out: Vec<&Key> = Vec::new();
        for key in &self.secret_key_list {
            if key.selected {
                out.push(&key.key);
            }
        }
        out
    }
}

impl<'a> Default for AppState<'a> {
    fn default() -> Self {
        Self {
            text_area: Default::default(),
            current_focus: Default::default(),
            list_state: Default::default(),
            secret_key_list: match init_secret_keys() {
                Ok(keys) => keys,
                Err(e) => {
                    // TODO
                    panic!("Couldn't retrieve secret keys: {}", e.to_string());
                }
            },
            msg: Default::default(),
        }
    }
}

impl<'a> Message {
    fn new(msg: String, msg_type: MessageType) -> Self {
        Message {
            msg: msg,
            msg_type: msg_type,
            time_stamp: SystemTime::now(),
        }
    }

    fn success_from(msg: &str) -> Self {
        Message::new(String::from(msg), MessageType::Success)
    }

    fn error_from(msg: &str, err: Option<String>) -> Self {
        match err {
            Some(e) => Message::new(format!("{}: {}", msg, e), MessageType::Error),
            None => Message::new(String::from(msg), MessageType::Error),
        }
    }

    fn is_valid(&self) -> bool {
        if let Some(expiration_time) = self.time_stamp.checked_add(Duration::from_secs(2)) {
            if SystemTime::now() < expiration_time {
                return true;
            }
        }
        false
    }
}

impl Default for Message {
    fn default() -> Self {
        Self {
            msg: Default::default(),
            msg_type: MessageType::Info,
            time_stamp: SystemTime::UNIX_EPOCH,
        }
    }
}

#[derive(Debug, Default, PartialEq)]
enum Focus {
    #[default]
    Main,
    TextArea,
    KeySelection,
}

struct AppConfig {
    gpg_ctx: Context,
    clipboard_ctx: ClipboardContext,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            gpg_ctx: match Context::from_protocol(gpgme::Protocol::OpenPgp) {
                Ok(mut ctx) => {
                    ctx.set_armor(true);
                    ctx
                }
                Err(e) => {
                    // TODO, feature lock
                    panic!("Couldn't create clipboard context: {}", e.to_string());
                }
            },
            clipboard_ctx: match ClipboardContext::new() {
                Ok(ctx) => ctx,
                Err(e) => {
                    // Dramatic, maybe just disable clipboard features? TODO
                    panic!("Couldn't create clipboard context: {}", e.to_string());
                }
            },
        }
    }
}

fn main() -> Result<()> {
    color_eyre::install()?;

    // setup application
    let mut terminal = ratatui::init();
    let mut app_state = AppState::default();
    let mut app_config = AppConfig::default();

    // main loop
    loop {
        // render frame
        terminal.draw(|frame| rendering::render(frame, &mut app_state))?;

        // handle key events
        let break_condition = event_handler::handle_key(&mut app_state, &mut app_config)?;
        if break_condition {
            break;
        }
    }

    // app shutdown, restore terminal
    ratatui::restore();
    Ok(())
}
