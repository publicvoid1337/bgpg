mod gpgme_backend;
mod gui;

use color_eyre::eyre::Result;
use tui_textarea::TextArea;

#[derive(Debug, Default)]
struct AppState<'a> {
    text_area: TextArea<'a>,
    current_focus: Focus,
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
    let mut app_state = AppState {
        text_area: TextArea::default(),
        current_focus: Focus::Main,
    };
    let result = gui::gui_run(terminal, app_state);

    ratatui::restore();
    result
}
