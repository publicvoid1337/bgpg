use cli_clipboard::ClipboardProvider;

use crate::{
    gpgme_backend::{clear_sign, decrypt, encrypt, import_key, verify},
    AppConfig, AppState, Message,
};

pub fn decrypt_h(app_state: &mut AppState, app_config: &mut AppConfig) {
    match decrypt(app_state, app_config) {
        Ok(_) => {
            app_state.msg = Message::success_from("Successfully decrypted message.");
        }
        Err(e) => {
            app_state.msg = Message::error_from("Couldn't decrypt message", Some(e.to_string()));
        }
    }
}

pub fn verify_h(app_state: &mut AppState, app_config: &mut AppConfig) {
    match verify(app_state, app_config) {
        Ok(_) => {
            app_state.msg = Message::success_from("Successfully verified message.");
        }
        Err(e) => {
            app_state.msg = Message::error_from("Couldn't verify message", Some(e.to_string()));
        }
    }
}

pub fn encrypt_callback(app_state: &mut AppState, app_config: &mut AppConfig) {
    match encrypt(app_state, app_config) {
        Ok(_) => {
            app_state.msg = Message::success_from("Successfully encrypted message.");
        }
        Err(e) => {
            app_state.msg = Message::error_from("Couldn't encrypt message", Some(e.to_string()));
        }
    }
}

pub fn clear_sign_h(app_state: &mut AppState, app_config: &mut AppConfig) {
    match clear_sign(app_state, app_config) {
        Ok(_) => {
            app_state.msg = Message::success_from("Successfully signed message.");
        }
        Err(e) => {
            app_state.msg = Message::error_from("Couldn't sign message", Some(e.to_string()));
        }
    }
}

pub fn copy_to_clipboard(app_state: &mut AppState, app_config: &mut AppConfig) {
    match app_config
        .clipboard_ctx
        .set_contents(app_state.text_area.lines().join("\n"))
    {
        Ok(_) => {
            app_state.msg = Message::success_from("Successfully copied to clipboard.");
        }
        Err(e) => {
            app_state.msg = Message::error_from("Couldn't copy to clipboard", Some(e.to_string()));
        }
    };
}

pub fn paste_from_clipboard(app_state: &mut AppState, app_config: &mut AppConfig) {
    let content = match app_config.clipboard_ctx.get_contents() {
        Ok(res) => res,
        Err(e) => {
            app_state.msg =
                Message::error_from("Couldn't paste from clipboard", Some(e.to_string()));
            return;
        }
    };
    app_state.text_area.insert_str(content);
}

pub fn import_key_h(app_state: &mut AppState, app_config: &mut AppConfig) {
    match import_key(app_state, app_config) {
        Ok(_) => {
            app_state.msg = Message::success_from("Key successfully imported.");
        }
        Err(e) => {
            app_state.msg = Message::error_from("Couldn't import key", Some(e.to_string()));
        }
    }
}
