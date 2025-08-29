use std::{error::Error, str::from_utf8};

use gpgme::{Context, Data, Key, Protocol};
use tui_textarea::TextArea;

use crate::AppState;

#[derive(Debug)]
pub struct SelectionKey {
    pub key: Key,
    pub selected: bool,
}

impl ToString for SelectionKey {
    fn to_string(&self) -> String {
        // assumes key only has one user + unsafe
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

pub fn decrypt(app_state: &mut AppState) -> Result<(), Box<dyn Error>> {
    let mut ctx = Context::from_protocol(Protocol::OpenPgp)?;
    ctx.set_armor(true);

    let cipher = Data::from_bytes(app_state.text_area.lines().join("\n"))?;
    let mut plain = Vec::new();

    ctx.decrypt(cipher, &mut plain)?;

    app_state.text_area = TextArea::from([String::from_utf8_lossy(&plain)]);

    Ok(())
}

pub fn verify(app_state: &mut AppState) -> Result<(), Box<dyn Error>> {
    let mut ctx = Context::from_protocol(Protocol::OpenPgp)?;
    ctx.set_armor(true);

    let cipher = Data::from_bytes(app_state.text_area.lines().join("\n"))?;
    let mut plain = Vec::new();

    ctx.verify_opaque(cipher, &mut plain)?;

    app_state.text_area = TextArea::from([String::from_utf8_lossy(&plain)]);

    Ok(())
}

pub fn encrypt(app_state: &mut AppState) -> Result<(), Box<dyn Error>> {
    let mut ctx = Context::from_protocol(Protocol::OpenPgp)?;
    ctx.set_armor(true);

    let recipients = app_state.get_selected_secret_keys();
    let plain = Data::from_bytes(app_state.text_area.lines().join("\n"))?;
    let mut cipher = Vec::new();

    ctx.encrypt(recipients, plain, &mut cipher)?;
    app_state.text_area = TextArea::from(
        cipher
            .chunks((app_state.text_area_width - 4).into())
            .map(|chunk| from_utf8(chunk).unwrap())
            .collect::<Vec<_>>(),
    );

    Ok(())
}

pub fn clear_sign(app_state: &mut AppState) -> Result<(), Box<dyn Error>> {
    let mut ctx = Context::from_protocol(Protocol::OpenPgp)?;
    ctx.set_armor(true);

    let text = Data::from_bytes(app_state.text_area.lines().join("\n"))?;
    let mut signed = Vec::new();

    ctx.sign(gpgme::SignMode::Clear, text, &mut signed)?;

    app_state.text_area = TextArea::from([String::from_utf8_lossy(&signed)]);

    Ok(())
}
