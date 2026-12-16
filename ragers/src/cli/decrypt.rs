use std::{fs, path::PathBuf};

use itertools::Itertools;
use same_file::is_same_file;
use secrecy::ExposeSecret;

use crate::{
    cli::{
        Action, DryRunArg, FailurePolicy, IdentityArg, NoDeleteArg, confirm_action,
        get_decrypted_content, get_identities,
    },
    context::Context,
    error::{ConfigError, Error, WithPath},
};
use ragers_core::config::{ProcessableFile, get_processable_files};

/// Entrypoint for decrypting logic. Attempts to decrypts files defined in `files_to_decrypt`, or
/// decrypt all files defined in config file if not provided.
///
/// `identities` indicate the identities to use while decrypting files.
/// `no_delete` declares if the encrypted files should be deleted or not after decryption.
/// `dry_run` only lists the files that would be decrypted and deleted, without prompting.
pub fn decrypt(
    ctx: &Context,
    files_to_decrypt: &Option<Vec<PathBuf>>,
    identities: &IdentityArg,
    no_delete: &NoDeleteArg,
    dry_run: &DryRunArg,
) -> Result<(), Error> {
    let config = ctx.obtain_config()?;

    let processable_files: Vec<_> = match files_to_decrypt {
        None => get_processable_files(config)
            .map_err(|err| ConfigError::Core(err, config.path.clone()))?
            .into_iter()
            .filter(|file| file.out.exists())
            .collect(),
        Some(selected_files) => get_processable_files(config)
            .map_err(|err| ConfigError::Core(err, config.path.clone()))?
            .into_iter()
            .filter(|file| {
                for select_file in selected_files {
                    if is_same_file(&file.out, select_file).unwrap_or(false) && file.out.exists() {
                        return true;
                    }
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
            println!("would decrypt: {}", file.src.display());
        }
        return Ok(());
    }

    let identities_struct = get_identities(ctx, &identities.path_to_identities(&config.base_path))?;
    let identities = identities_struct.iter().map(|i| i.as_ref()).collect_vec();

    if !ctx.cli.no_prompt && !confirm_action(&processable_files, Action::Decryption) {
        return Ok(());
    };

    let mut files_to_delete: Vec<PathBuf> = Vec::new();

    for file in processable_files {
        match process_file(&file, &identities) {
            Ok(_) => {
                println!("decrypted: {}", file.src.display());
                files_to_delete.push(file.out);
            }
            Err(err) => match &ctx.cli.on_failure {
                FailurePolicy::Abort => return Err(err),
                FailurePolicy::Ignore => {
                    println!("ignored: {}", file.out.display());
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

/// Process a singular file to be decrypted.
/// Simply decrypt its content and write it in its output.
/// Checks are assumed to have been done previously.
/// IO errors may still arise.
fn process_file(file: &ProcessableFile, identities: &[&dyn age::Identity]) -> Result<(), Error> {
    let decrypted_content = {
        let encrypted_content = std::fs::read(&file.out).result_with_path(Some(&file.out))?;
        get_decrypted_content(&encrypted_content, identities)?
    };

    std::fs::write(&file.src, decrypted_content.expose_secret())
        .result_with_path(Some(&file.src))?;

    Ok(())
}
