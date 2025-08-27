use color_eyre::eyre::Result;
use ratatui::{crossterm::event::{self, Event}, layout::{Constraint::{Fill, Percentage}, Layout}, widgets::{Paragraph, Widget}, DefaultTerminal, Frame};
use tui_textarea::TextArea;

pub fn gui_run(mut terminal: DefaultTerminal, mut text_area: TextArea) -> Result<()> {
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
    let [text_field_area, misc_area] = Layout::vertical([Percentage(70), Fill(1)])
        .margin(1)
        .areas(frame.area());

    //Block::bordered()
    //    .border_type(BorderType::Rounded)
    //    .render(border_area, frame.buffer_mut());
    
    text_area
        .render(text_field_area, frame.buffer_mut());

    Paragraph::new("d - decrypt, v - verify")
        .render(misc_area, frame.buffer_mut());
}