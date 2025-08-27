use std::error::Error;

use gpgme::{Context, Data, Protocol};

use crate::AppState;

pub fn decrypt(app_state: &mut AppState) -> Result<(), Box<dyn Error>> {
    let mut ctx = Context::from_protocol(Protocol::OpenPgp)?;
    ctx.set_armor(true);

    let mut cipher = Data::from_bytes(app_state.text_area.lines().join("\n"))?;
    let mut plain = Vec::new();

    ctx.decrypt(&mut cipher, &mut plain)?;

    print!("{}", String::from_utf8_lossy(&plain));

    Ok(())
}
