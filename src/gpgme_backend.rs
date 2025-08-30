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

    let data = String::from_utf8_lossy(&cipher);
    app_state.text_area = TextArea::from(format_experimental(data.to_string()));

    Ok(())
}

pub fn clear_sign(app_state: &mut AppState) -> Result<(), Box<dyn Error>> {
    let mut ctx = Context::from_protocol(Protocol::OpenPgp)?;
    ctx.set_armor(true);

    let text = Data::from_bytes(app_state.text_area.lines().join("\n"))?;
    let mut signed = Vec::new();

    ctx.sign(gpgme::SignMode::Clear, text, &mut signed)?;

    let data = String::from_utf8_lossy(&signed);
    app_state.text_area = TextArea::from(format_experimental(data.to_string()));

    Ok(())
}

fn format_experimental(str: String) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();

    let mut prev: Option<char> = None;
    let mut substr = String::new();

    let mut block = true;
    let mut closing = false;
    let mut nl_counter: u8 = 0;

    for curr in str.chars() {
        if (curr == '-') & !block {
            out.push(substr);
            substr = String::new();

            block = true;
            nl_counter = 0;
        }

        if let Some(prev) = prev {
            if (prev == '-') & (curr != '-') {
                if closing {
                    out.push(substr);
                    substr = String::new();

                    closing = false;
                    block = false;
                    nl_counter = 0;
                } else {
                    closing = true
                }
            }
        }

        if nl_counter == 76 {
            out.push(substr);
            substr = String::new();

            nl_counter = 0;
        }

        substr.push(curr);
        prev = Some(curr);
        nl_counter += 1;
    }
    out.push(substr);

    out
}
