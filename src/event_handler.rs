use std::time::Duration;

use color_eyre::eyre::Result;
use ratatui::crossterm::event::{self, poll, Event, KeyEvent, KeyModifiers};
use tui_textarea::TextArea;

use crate::{
    hooks::{
        clear_sign_h, copy_to_clipboard, decrypt_h, encrypt_callback, import_key_h,
        paste_from_clipboard, verify_h,
    },
    AppConfig, AppState, Focus, Message,
};

pub fn handle_key(app_state: &mut AppState, app_config: &mut AppConfig) -> Result<bool> {
    if poll(Duration::from_secs(2))? {
        if let Event::Key(key) = event::read()? {
            match app_state.current_focus {
                Focus::Main => return Ok(handle_key_main(key, app_state, app_config)),
                Focus::TextArea => {
                    if handle_key_text_field(key, app_state, app_config) {
                        app_state.current_focus = Focus::Main;
                    }
                }
                Focus::KeySelection => {
                    if handle_key_selection(key, app_state, app_config) {
                        app_state.current_focus = Focus::Main;
                    }
                }
            }
        }
    }
    Ok(false)
}

fn handle_key_main(key: KeyEvent, app_state: &mut AppState, app_config: &mut AppConfig) -> bool {
    match key.code {
        event::KeyCode::Esc => return true,
        event::KeyCode::Char(c) => match c {
            // focus text area
            't' => app_state.current_focus = Focus::TextArea,
            // decrypt
            'd' => decrypt_h(app_state, app_config),
            // verify
            'v' => verify_h(app_state, app_config),
            // encrypt
            'e' => app_state.current_focus = Focus::KeySelection,
            // clear sign
            's' => clear_sign_h(app_state, app_config),
            //import key
            'i' => import_key_h(app_state, app_config),
            _ => {}
        },
        _ => {}
    }
    false
}

fn handle_key_text_field(
    key: KeyEvent,
    app_state: &mut AppState,
    app_config: &mut AppConfig,
) -> bool {
    match key.code {
        event::KeyCode::Esc => return true,
        event::KeyCode::Char(c) => {
            if key.modifiers.contains(KeyModifiers::CONTROL) {
                match c {
                    // copy to clipboard
                    'c' => copy_to_clipboard(app_state, app_config),
                    // paste from clipboard
                    'v' => paste_from_clipboard(app_state, app_config),
                    // clear text area
                    'd' => app_state.text_area = TextArea::default(),
                    _ => {}
                }
            }
        }
        _ => {}
    }
    app_state.text_area.input(key);
    false
}

fn handle_key_selection(
    key: KeyEvent,
    app_state: &mut AppState,
    app_config: &mut AppConfig,
) -> bool {
    match key.code {
        // return to state MAIN
        event::KeyCode::Esc => return true,
        // focus next key
        event::KeyCode::Down => app_state.list_state.select_next(),
        // focus previous key
        event::KeyCode::Up => app_state.list_state.select_previous(),
        // select currently focused key
        event::KeyCode::Enter => {
            if let Some(index) = app_state.list_state.selected() {
                if let Some(key) = app_state.secret_key_list.get_mut(index) {
                    key.selected = !key.selected;
                }
            }
        }
        // finish selection
        // only used for encrpyt right now
        event::KeyCode::Char('f') => {
            if app_state.get_selected_secret_keys().len() < 1 {
                app_state.msg = Message::error_from("Select at least 1 secret key!", None);
                return false;
            }
            encrypt_callback(app_state, app_config);
            return true;
        }
        _ => {}
    }
    false
}
