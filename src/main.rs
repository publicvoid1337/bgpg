use color_eyre::eyre::Result;
use ratatui::{crossterm::{self, event::{self, Event}}, layout::{Constraint, Layout}, symbols::border, text, widgets::{Block, BorderType, Widget}, DefaultTerminal, Frame};
use tui_textarea::TextArea;

#[derive(Debug, Default)]
struct AppState {
    text_value: String
}

fn main() -> Result<()> {
    color_eyre::install()?;

    let terminal = ratatui::init();
    let mut text_area = TextArea::default();
    let result = gui_run(terminal, text_area);

    ratatui::restore();
    result
}

fn gui_run(mut terminal: DefaultTerminal, mut text_area: TextArea) -> Result<()> {
    loop {
        //Rendering
        terminal.draw(|frame| render(frame, &text_area))?;

        // Input handling
        if let Event::Key(key) = event::read()? {
            match key.code {
                event::KeyCode::Esc => { break; }
                _ => {}
            }

            text_area.input(key);
        }
    }
    Ok(())
}

fn render(frame: &mut Frame, text_area: &TextArea) {
    let [border_area] = Layout::vertical([Constraint::Fill(1)])
        .margin(1)
        .areas(frame.area());

    Block::bordered()
        .border_type(BorderType::Rounded)
        .render(border_area, frame.buffer_mut());
    
    text_area
        .render(border_area, frame.buffer_mut());
}