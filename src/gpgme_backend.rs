use std::error::Error;

use gpgme::{Context, Data, Key, Protocol, SignMode};
use tui_textarea::TextArea;

use crate::{AppConfig, AppState};

#[derive(Debug)]
/// Simple wrapper around a gpgme Key object, that allows to
/// specify if the key was "selected".
pub struct SelectionKey {
    pub key: Key,
    pub selected: bool,
}

impl ToString for SelectionKey {
    fn to_string(&self) -> String {
        // assumes key only has one user
        let user = match self.key.user_ids().next() {
            Some(id) => id,
            None => {
                return String::from("Couldn't retrieve user information from key!");
            }
        };

        format!(
            "{} {} [{}]",
            user.name().unwrap_or("(no name)"),
            user.email().unwrap_or("(no email)"),
            self.key.fingerprint().unwrap_or("(no fingerprint)")
        )
    }
}

// TODO, maybe rework
pub fn init_secret_keys() -> Result<Vec<SelectionKey>, Box<dyn Error>> {
    let mut ctx = Context::from_protocol(Protocol::OpenPgp)?;
    ctx.set_armor(true);

    let mut out: Vec<SelectionKey> = Vec::new();
    for key in ctx.secret_keys()? {
        out.push(SelectionKey {
            key: key?,
            selected: false,
        });
    }

    Ok(out)
}

/// Reads the content of the TextArea from the given AppState
/// and tries to decrypt it.
///
/// Returns Ok if the decryption was successfull. In this case,
/// the result will be written to the given TextArea.
pub fn decrypt(app_state: &mut AppState, app_config: &mut AppConfig) -> Result<(), Box<dyn Error>> {
    let cipher = Data::from_bytes(app_state.text_area.lines().join("\n"))?;
    let mut plain = Vec::new();

    app_config.gpg_ctx.decrypt(cipher, &mut plain)?;
    app_state.text_area = TextArea::from(String::from_utf8_lossy(&plain).split("\n"));
    Ok(())
}

/// Reads the content of the TextArea from the given AppState
/// and tries to verify it.
///
/// Returns Ok if the verification was successfull. In this case,
/// the result will be written to the given TextArea.
pub fn verify(app_state: &mut AppState, app_config: &mut AppConfig) -> Result<(), Box<dyn Error>> {
    let cipher = Data::from_bytes(app_state.text_area.lines().join("\n"))?;
    let mut plain = Vec::new();

    app_config.gpg_ctx.verify_opaque(cipher, &mut plain)?;
    app_state.text_area = TextArea::from(String::from_utf8_lossy(&plain).split("\n"));
    Ok(())
}

/// Reads the content of the TextArea from the given AppState
/// and tries to encrypt it.
///
/// Returns Ok if the encryption was successfull. In this case,
/// the result will be written to the given TextArea.
pub fn encrypt(app_state: &mut AppState, app_config: &mut AppConfig) -> Result<(), Box<dyn Error>> {
    let recipients = app_state.get_selected_secret_keys();
    let plain = Data::from_bytes(app_state.text_area.lines().join("\n"))?;
    let mut cipher = Vec::new();

    app_config.gpg_ctx.encrypt(recipients, plain, &mut cipher)?;
    app_state.text_area = TextArea::from(String::from_utf8_lossy(&cipher).split("\n"));
    Ok(())
}

/// Reads the content of the TextArea from the given AppState
/// and tries to sign it.
///
/// Returns Ok if the signing process was successfull. In this case,
/// the result will be written to the given TextArea.
pub fn clear_sign(
    app_state: &mut AppState,
    app_config: &mut AppConfig,
) -> Result<(), Box<dyn Error>> {
    let text = Data::from_bytes(app_state.text_area.lines().join("\n"))?;
    let mut signed = Vec::new();

    app_config
        .gpg_ctx
        .sign(SignMode::Clear, text, &mut signed)?;
    app_state.text_area = TextArea::from(String::from_utf8_lossy(&signed).split("\n"));
    Ok(())
}

// TODO, seems broken
pub fn import_key(
    app_state: &mut AppState,
    app_config: &mut AppConfig,
) -> Result<(), Box<dyn Error>> {
    let key = Data::from_bytes(app_state.text_area.lines().join("\n"))?;
    app_config.gpg_ctx.import(key)?;
    Ok(())
}
