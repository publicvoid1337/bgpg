mod gpgme_backend;
mod gui;

use std::time::{Duration, SystemTime};

use color_eyre::eyre::Result;
use gpgme::Key;
use ratatui::widgets::ListState;
use tui_textarea::TextArea;

use crate::gpgme_backend::SelectionKey;

#[derive(Debug, Default)]
struct AppState<'a> {
    text_area: TextArea<'a>,
    text_area_width: u16,
    current_focus: Focus,
    list_state: ListState,
    secret_key_list: Option<Vec<SelectionKey>>,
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
    fn get_selected_secret_keys(&self) -> Option<Vec<&Key>> {
        if let Some(keys) = &self.secret_key_list {
            let mut out: Vec<&Key> = Vec::new();
            for key in keys {
                if key.selected {
                    out.push(&key.key);
                }
            }
            return Some(out);
        }
        None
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

fn main() -> Result<()> {
    color_eyre::install()?;

    // Setup application
    let terminal = ratatui::init();
    let mut app_state = AppState::default();
    //app_state.current_focus = Focus::KeySelection;
    let result = gui::gui_run(terminal, app_state);

    ratatui::restore();
    result
}
