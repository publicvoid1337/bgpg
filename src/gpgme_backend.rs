use std::error::Error;

use gpgme::{Context, Data, Protocol};
use tui_textarea::TextArea;

use crate::AppState;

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
    todo!()
}
