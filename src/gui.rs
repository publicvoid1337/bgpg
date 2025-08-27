use color_eyre::eyre::Result;
use ratatui::{crossterm::event::{self, Event}, layout::{Constraint::{Fill, Percentage}, Layout}, widgets::{Paragraph, Widget}, DefaultTerminal, Frame};

use crate::AppState;

pub fn gui_run(mut terminal: DefaultTerminal, mut app_state: AppState) -> Result<()> {
    loop {
        //Rendering
        terminal.draw(|frame| render(frame, &app_state))?;

        // Input handling
        if let Event::Key(key) = event::read()? {
            match key.code {
                event::KeyCode::Esc => { break; }
                _ => {}
            }

            app_state.text_area.input(key);
        }
    }
    Ok(())
}

fn render(frame: &mut Frame, app_state: &AppState) {
    let [text_field_area, misc_area] = Layout::vertical([Percentage(70), Fill(1)])
        .margin(1)
        .areas(frame.area());

    //Block::bordered()
    //    .border_type(BorderType::Rounded)
    //    .render(border_area, frame.buffer_mut());
    
    app_state.text_area
        .render(text_field_area, frame.buffer_mut());

    Paragraph::new("d - decrypt, v - verify")
        .render(misc_area, frame.buffer_mut());
}