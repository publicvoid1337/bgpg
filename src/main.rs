mod gui;
mod gpgme_backend;

use color_eyre::eyre::Result;
use ratatui::{widgets::{Block, Borders}};
use tui_textarea::TextArea;

#[derive(Debug, Default)]
struct AppState<'a> {
    text_area: TextArea<'a>
}

fn main() -> Result<()> {
    color_eyre::install()?;

    // Setup application
    let terminal = ratatui::init();
    let mut app_state = AppState { text_area: TextArea::default() };
    app_state.text_area
        .set_block(Block::default().borders(Borders::ALL));
    let result = gui::gui_run(terminal, app_state);

    ratatui::restore();
    result
}