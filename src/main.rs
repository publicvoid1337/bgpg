mod gui;
mod gpgme_backend;

use color_eyre::eyre::Result;
use ratatui::widgets::{Block, Borders};
use tui_textarea::TextArea;

#[derive(Debug, Default)]
struct AppState {
    text_value: String
}

fn main() -> Result<()> {
    color_eyre::install()?;

    let terminal = ratatui::init();
    let mut text_area = TextArea::default();
    text_area
        .set_block(Block::default().borders(Borders::ALL));
    let result = gui::gui_run(terminal, text_area);

    ratatui::restore();
    result
}