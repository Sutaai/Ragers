use std::{fs, path::PathBuf};

use itertools::Itertools;
use same_file::is_same_file;
use secrecy::{ExposeSecret, SecretBox};

use crate::{
    cli::{Action, DryRunArg, FailurePolicy, NoDeleteArg, confirm_action, get_encrypted_content},
    context::Context,
    error::{ConfigError, Error, WithPath},
    recipients_factory::RecipientsFactory,
};
use ragers_core::config::{ProcessableFile, get_processable_files};

/// Entrypoint for encrypotion logic. Attempts to encrypt files defined in `files_to_encrypt`, or
/// encrypt all files defined in config file if not provided.
///
/// `no_delete` declares if the encrypted files should be deleted or not after decryption.
/// `dry_run` only lists the files that would be encrypted and deleted, without prompting.
pub fn encrypt(
    ctx: &Context,
    files_to_encrypt: &Option<Vec<PathBuf>>,
    no_delete: &NoDeleteArg,
    dry_run: &DryRunArg,
) -> Result<(), Error> {
    let config = ctx.obtain_config()?;

    let processable_files: Vec<_> = match files_to_encrypt {
        None => get_processable_files(config)
            .map_err(|err| ConfigError::Core(err, config.path.clone()))?
            .into_iter()
            .filter(|file| file.src.exists())
            .collect(),
        Some(selected_files) => get_processable_files(config)
            .map_err(|err| ConfigError::Core(err, config.path.clone()))?
            .into_iter()
            .filter(|file| {
                for select_file in selected_files {
                    if is_same_file(&file.src, select_file).unwrap_or(false) && file.src.exists() {
                        return true;
                    };
                }
                false
            })
            .collect(),
    };

    if processable_files.is_empty() {
        return Err(Error::NoFilesToProcess);
    }

    if dry_run.dry_run {
        for file in &processable_files {
            println!("would encrypt: {}", file.out.display());
        }
        return Ok(());
    }

    if !ctx.cli.no_prompt && !confirm_action(&processable_files, Action::Encryption) {
        return Ok(());
    }

    let mut files_to_delete: Vec<PathBuf> = Vec::new();

    let recipients_factory = RecipientsFactory::new(config);

    for file in processable_files {
        match process_file(ctx, &recipients_factory, &file) {
            Ok(_) => {
                println!("encrypted: {}", file.out.display());
                files_to_delete.push(file.src);
            }
            Err(err) => match &ctx.cli.on_failure {
                FailurePolicy::Abort => return Err(err),
                FailurePolicy::Ignore => {
                    println!("ignored: {}", file.src.display());
                    continue;
                }
                FailurePolicy::AbortAtomic => unimplemented!(),
            },
        };
    }

    if !no_delete.no_delete {
        for file in files_to_delete {
            fs::remove_file(&file).result_with_path(Some(&file))?;
            println!("deleted: {}", file.display());
        }
    }

    Ok(())
}

/// Process a singular file to be encrypted.
/// Simply encrypt its content and write it in its output.
/// Checks are assumed to have been done previously.
/// IO errors may still arise.
fn process_file(
    ctx: &Context,
    recipients_factory: &RecipientsFactory,
    file: &ProcessableFile,
) -> Result<(), Error> {
    let dyn_recipients =
        recipients_factory.obtain_for_file(file, &mut ctx.stdin_guard.borrow_mut())?;
    let recipients = dyn_recipients.iter().map(|i| i.as_ref()).collect_vec();

    let encrypted_content = {
        let raw_content = SecretBox::new(Box::new(
            std::fs::read(&file.src).result_with_path(Some(&file.src))?,
        ));
        get_encrypted_content(
            raw_content.expose_secret(),
            &recipients,
            file.use_armor_format,
        )?
    };

    std::fs::write(&file.out, &encrypted_content).result_with_path(Some(&file.out))?;

    Ok(())
}
