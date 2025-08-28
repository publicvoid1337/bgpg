mod gpgme_backend;
mod gui;

use color_eyre::eyre::Result;
use ratatui::widgets::ListState;
use tui_textarea::TextArea;

use crate::gpgme_backend::SelectionKey;

#[derive(Debug, Default)]
struct AppState<'a> {
    text_area: TextArea<'a>,
    current_focus: Focus,
    list_state: ListState,
    secret_key_list: Option<Vec<SelectionKey>>,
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
