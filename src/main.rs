mod gpgme_backend;
mod gui;

use std::time::SystemTime;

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
    error_msg: Option<(&'a str, SystemTime)>,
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
    let result = gui::gui_run(terminal, app_state);

    ratatui::restore();
    result
}
