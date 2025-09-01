use ratatui::{
    layout::{
        Constraint::{Fill, Percentage},
        Layout,
    },
    style::{Color, Modifier, Style, Stylize},
    text::Span,
    widgets::{
        Block, BorderType, Borders, List, ListItem, Paragraph, Scrollbar, ScrollbarOrientation,
        ScrollbarState, Widget,
    },
    Frame,
};

use crate::{AppState, Focus, MessageType};

// This function is responisble for rendering the application,
// given the current AppState.
pub fn render(frame: &mut Frame, app_state: &mut AppState) {
    // Custom render configuration depending on current focus
    let text_area_border_color;
    let mut info_text: String;
    match app_state.current_focus {
        Focus::Main => {
            text_area_border_color = Color::White;
            info_text = String::from(
                "t - focus terminal, esc - exit application | d - decrypt, v - verify, e - encrypt, s - clearsign, i - import key",
            );
        }
        Focus::TextArea => {
            text_area_border_color = Color::Yellow;
            info_text = String::from("esc - back to main | Ctrl + c - copy, v - paste, d - delete");
        }
        Focus::KeySelection => {
            text_area_border_color = Color::White;
            info_text = String::from("esc - back to main, f - confirm selection");
        }
    }

    // Application layout
    let [text_field_area, selection_area, info_text_area] =
        Layout::vertical([Percentage(70), Percentage(25), Fill(1)])
            .margin(1)
            .areas(frame.area());

    let [text_area, scrollbar_area] = Layout::horizontal([Percentage(98), Fill(1)])
        .margin(1)
        .areas(text_field_area);

    // Render text area
    Block::bordered()
        .border_type(BorderType::Rounded)
        .borders(Borders::ALL)
        .border_style(text_area_border_color)
        .render(text_field_area, frame.buffer_mut());

    app_state.text_area.render(text_area, frame.buffer_mut());

    // Render scrollbar
    let scrollbar = Scrollbar::new(ScrollbarOrientation::VerticalRight)
        .begin_symbol(Some("↑"))
        .end_symbol(Some("↓"))
        .style(Color::Gray);

    let x: u16 = text_area.height;
    let mut scrollbar_state = ScrollbarState::new(
        app_state
            .text_area
            .lines()
            .len()
            .checked_sub(usize::from(x))
            .unwrap_or(0),
    )
    .position(
        app_state
            .text_area
            .cursor()
            .0
            .checked_sub(usize::from(x))
            .unwrap_or(0),
    );

    frame.render_stateful_widget(scrollbar, scrollbar_area, &mut scrollbar_state);

    // Render selection area
    if app_state.current_focus == Focus::KeySelection {
        let [inner_area] = Layout::vertical([Fill(1)]).margin(1).areas(selection_area);

        // Render block around keylist
        Block::bordered()
            .border_type(BorderType::Rounded)
            .border_style(Color::Yellow)
            .render(selection_area, frame.buffer_mut());

        // Render key list
        let secret_keys = &app_state.secret_key_list;
        let selection_list = List::new(secret_keys.iter().map(|key| {
            let value = if key.selected {
                Span::styled(
                    key.to_string(),
                    Style::default().add_modifier(Modifier::UNDERLINED),
                )
            } else {
                Span::raw(key.to_string())
            };
            ListItem::new(value)
        }))
        .highlight_symbol("> ");

        frame.render_stateful_widget(selection_list, inner_area, &mut app_state.list_state);
    }

    // Render info text
    let mut info_text_color = Color::White;
    if app_state.msg.is_valid() {
        info_text = app_state.msg.msg.clone();
        match app_state.msg.msg_type {
            MessageType::Success => info_text_color = Color::Green,
            MessageType::Info => info_text_color = Color::Yellow,
            MessageType::Error => info_text_color = Color::LightRed,
        }
    }

    Paragraph::new(info_text)
        .alignment(ratatui::layout::Alignment::Center)
        .fg(info_text_color)
        .render(info_text_area, frame.buffer_mut());
}
