use age::secrecy::ExposeSecret;

use crate::{context::Context, error::Error};

/// Generate a new keys pair.
pub fn genkey(ctx: &Context, create_x25519_instead: &bool) -> Result<(), Error> {
    let (identity, public_key) = match create_x25519_instead {
        false => {
            let identity = age::pq::Identity::generate();
            let public_key = identity.to_public();
            (identity.to_string(), public_key.to_string())
        }
        true => {
            println!(
                "Warning: X25519 (what you are generating) is NOT post-quantum resilient. You are strongly advised to generate a PQ key instead."
            );

            #[allow(deprecated)]
            let identity = age::x25519::Identity::generate();
            let public_key = identity.to_public();
            (identity.to_string(), public_key.to_string())
        }
    };

    let current_time = time::OffsetDateTime::now_utc()
        .format(&time::format_description::well_known::Rfc3339)
        .expect("invalid date - unparseable");

    println!("# created: {}", current_time);
    println!("# public key: {}", public_key);
    println!("{}", identity.expose_secret());

    Ok(())
}
