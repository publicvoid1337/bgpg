use color_eyre::eyre::Result;
use crossterm::event::{self, Event};
use ratatui::DefaultTerminal;

fn main() -> Result<()> {
    color_eyre::install()?;

    let terminal = ratatui::init();
    let result = gui_run(terminal);

    ratatui::restore();
    result
}

fn gui_run(mut terminal: DefaultTerminal) -> Result<()> {
    loop {
        // Input handling
        if let Event::Key(key) = event::read()? {
            match key.code {
                event::KeyCode::Esc => { break; }
                _ => {}
            }
        }

        //Rendering
    }
    Ok(())
}
