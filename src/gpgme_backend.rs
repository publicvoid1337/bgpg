use std::error::Error;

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
        let user = self.key.user_ids().next().unwrap();

        format!(
            "{} {} [{}]",
            user.name().unwrap_or("(no name)"),
            user.email().unwrap_or("(no email)"),
            self.key.fingerprint().unwrap()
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

    let mut cipher = Data::from_bytes(app_state.text_area.lines().join("\n"))?;
    let mut plain = Vec::new();

    ctx.decrypt(&mut cipher, &mut plain)?;

    app_state.text_area = TextArea::from([String::from_utf8_lossy(&plain)]);

    Ok(())
}

pub fn verify(app_state: &mut AppState) -> Result<(), Box<dyn Error>> {
    let mut ctx = Context::from_protocol(Protocol::OpenPgp)?;
    ctx.set_armor(true);

    let mut cipher = Data::from_bytes(app_state.text_area.lines().join("\n"))?;
    let mut plain = Vec::new();

    ctx.verify_opaque(&mut cipher, &mut plain)?;

    app_state.text_area = TextArea::from([String::from_utf8_lossy(&plain)]);

    Ok(())
}

pub fn encrypt(app_state: &mut AppState) -> Result<(), Box<dyn Error>> {
    let mut ctx = Context::from_protocol(Protocol::OpenPgp)?;
    ctx.set_armor(true);

    if let Some(keys) = app_state.get_selected_secret_keys() {
        if let Some(key) = keys.into_iter().next() {
            let plain = Data::from_bytes(app_state.text_area.lines().join("\n"))?;
            let mut cipher = Vec::new();

            ctx.encrypt(Some(key), plain, &mut cipher)?;
            app_state.text_area = TextArea::from(
                cipher
                    .chunks((app_state.text_area_width - 4).into())
                    .map(|chunk| std::str::from_utf8(chunk).unwrap())
                    .collect::<Vec<_>>(),
            );

            //app_state.text_area = TextArea::from([String::from_utf8_lossy(&cipher)]);
            return Ok(());
        } else {
            //  No key slected
            todo!()
        }
    }

    // No secret key list
    todo!()
}
