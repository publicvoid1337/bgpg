use color_eyre::{eyre::Result, owo_colors::OwoColorize};
use ratatui::{
    crossterm::event::{self, Event, KeyEvent},
    layout::{
        Constraint::{Fill, Percentage},
        Layout,
    },
    style::{Color, Style},
    widgets::{Block, Borders, Paragraph, Widget},
    DefaultTerminal, Frame,
};

use crate::{
    gpgme_backend::{decrypt, verify},
    AppState, Focus,
};

pub fn gui_run(mut terminal: DefaultTerminal, mut app_state: AppState) -> Result<()> {
    loop {
        //Rendering
        terminal.draw(|frame| render(frame, &mut app_state))?;

        // Input handling
        if let Event::Key(key) = event::read()? {
            match app_state.current_focus {
                Focus::Main => {
                    if handle_key_main(key, &mut app_state) {
                        break;
                    }
                }
                Focus::TextArea => {
                    if handle_key_text_field(key, &mut app_state) {
                        app_state.current_focus = Focus::Main;
                    }
                }
                Focus::KeySelection => todo!(),
            }
        }
    }
    Ok(())
}

fn handle_key_main(key: KeyEvent, app_state: &mut AppState) -> bool {
    match key.code {
        event::KeyCode::Esc => {
            return true;
        }
        event::KeyCode::Char(c) => match c {
            't' => app_state.current_focus = Focus::TextArea,
            'd' => {
                decrypt(app_state);
            }
            'v' => {
                verify(app_state);
            }
            _ => {}
        },
        _ => {}
    }
    false
}

fn handle_key_text_field(key: KeyEvent, app_state: &mut AppState) -> bool {
    match key.code {
        event::KeyCode::Esc => {
            return true;
        }
        _ => {}
    }
    app_state.text_area.input(key);
    false
}

fn render(frame: &mut Frame, app_state: &mut AppState) {
    let [text_field_area, misc_area] = Layout::vertical([Percentage(70), Fill(1)])
        .margin(1)
        .areas(frame.area());

    let text_area_border_color = if app_state.current_focus == Focus::TextArea {
        Color::Yellow
    } else {
        Color::White
    };
    app_state.text_area.set_block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(text_area_border_color),
    );

    app_state
        .text_area
        .render(text_field_area, frame.buffer_mut());

    Paragraph::new("t - focus terminal, d - decrypt, v - verify")
        .render(misc_area, frame.buffer_mut());
}
