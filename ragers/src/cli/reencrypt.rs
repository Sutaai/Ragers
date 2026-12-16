use std::path::Path;

use itertools::Itertools;
use secrecy::ExposeSecret;

use crate::{
    cli::{
        Action, DryRunArg, FailurePolicy, IdentityArg, confirm_action, get_decrypted_content,
        get_encrypted_content, get_identities,
    },
    context::Context,
    error::{ConfigError, Error, WithPath},
    recipients_factory::RecipientsFactory,
};
use ragers_core::config::{ProcessableFile, get_processable_files};

/// Entrypoint for re-encrypting logic. Decrypts every encrypted file defined in the config file
/// and encrypts it again to the recipients currently defined for it.
///
/// Files whose source is present in the workspace are left untouched.
/// `dry_run` only lists the files that would be processed, without prompting or writing.
pub fn reencrypt(
    ctx: &Context,
    identities: &IdentityArg,
    dry_run: &DryRunArg,
) -> Result<(), Error> {
    let config = ctx.obtain_config()?;

    let mut processable_files: Vec<_> = Vec::new();
    for file in
        get_processable_files(config).map_err(|err| ConfigError::Core(err, config.path.clone()))?
    {
        if needs_reencryption(&file.src, &file.out) {
            processable_files.push(file);
        } else if file.src.exists() {
            println!("skipping: {}", file.src.display());
        }
    }

    if processable_files.is_empty() {
        return Err(Error::NoFilesToProcess);
    }

    if dry_run.dry_run {
        for file in &processable_files {
            println!("would re-encrypt: {}", file.out.display());
        }
        return Ok(());
    }

    let identities_struct = get_identities(ctx, &identities.path_to_identities(&config.base_path))?;
    let identities = identities_struct.iter().map(|i| i.as_ref()).collect_vec();

    if !ctx.cli.no_prompt && !confirm_action(&processable_files, Action::Reencryption) {
        return Ok(());
    }

    let recipients_factory = RecipientsFactory::new(config);

    for file in processable_files {
        match process_file(ctx, &recipients_factory, &identities, &file) {
            Ok(_) => println!("rotated: {}", file.out.display()),
            Err(err) => match &ctx.cli.on_failure {
                FailurePolicy::Abort => return Err(err),
                FailurePolicy::Ignore => println!("ignored: {}", file.out.display()),
                FailurePolicy::AbortAtomic => unimplemented!(),
            },
        };
    }

    Ok(())
}

/// A file needs re-encryption when its encrypted output exists and its source is not present in
/// the workspace. A present source means the file is currently decrypted, and must be left alone.
fn needs_reencryption(src: &Path, out: &Path) -> bool {
    !src.exists() && out.exists()
}

/// Process a singular file to be re-encrypted.
/// Decrypt its output in memory, then encrypt it again to the recipients of the file and write it
/// back to its output. Nothing is written if decryption or encryption fails.
/// Checks are assumed to have been done previously.
/// IO errors may still arise.
fn process_file(
    ctx: &Context,
    recipients_factory: &RecipientsFactory,
    identities: &[&dyn age::Identity],
    file: &ProcessableFile,
) -> Result<(), Error> {
    let decrypted_content = {
        let encrypted_content = std::fs::read(&file.out).result_with_path(Some(&file.out))?;
        get_decrypted_content(&encrypted_content, identities)?
    };

    let dyn_recipients =
        recipients_factory.obtain_for_file(file, &mut ctx.stdin_guard.borrow_mut())?;
    let recipients = dyn_recipients.iter().map(|r| r.as_ref()).collect_vec();

    let encrypted_content = get_encrypted_content(
        decrypted_content.expose_secret(),
        &recipients,
        file.use_armor_format,
    )?;

    std::fs::write(&file.out, &encrypted_content).result_with_path(Some(&file.out))?;

    Ok(())
}
