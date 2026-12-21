use std::{fs, path::PathBuf};

use itertools::Itertools;
use ragers_core::config::get_processable_files;
use same_file::is_same_file;
use secrecy::{ExposeSecret, SecretBox};

use crate::{
    cli::{
        IdentityArg, get_decrypted_content, get_encrypted_content, get_identities,
        get_ragers_editor,
    },
    context::Context,
    error::{ConfigError, Error, WithPath},
    recipients_factory::RecipientsFactory,
};

pub fn edit(ctx: &Context, file_to_edit: &PathBuf, identities: &IdentityArg) -> Result<(), Error> {
    if ctx.cli.no_prompt {
        return Err(Error::PromptingRequiredWithNoPrompt);
    }

    let config = ctx.obtain_config()?;

    let matching_file = get_processable_files(config)
        .map_err(|err| ConfigError::Core(err, config.path.clone()))?
        .into_iter()
        .find(|file| {
            is_same_file(&file.src, file_to_edit)
                .ok()
                .is_some_and(|p| p)
                || is_same_file(&file.out, file_to_edit)
                    .ok()
                    .is_some_and(|p| p)
        })
        .ok_or_else(|| Error::NoFilesToProcess)?;

    let is_encrypted = is_same_file(&matching_file.out, file_to_edit).is_ok();
    let file_path = if is_encrypted {
        println!("info: matching against an encrypted file");
        &matching_file.out
    } else {
        println!("info: matching against a source file");
        &matching_file.src
    };

    let raw_content = {
        let buffer = if is_encrypted {
            let identities =
                get_identities(ctx, &identities.path_to_identities(&config.base_path))?;
            let identities_refs: Vec<&dyn age::Identity> =
                identities.iter().map(|i| i.as_ref()).collect();
            let encrypted_content = fs::read(file_path).result_with_path(Some(file_path))?;
            get_decrypted_content(&encrypted_content, &identities_refs)?
        } else {
            SecretBox::new(Box::new(
                fs::read(file_path).result_with_path(Some(file_path))?,
            ))
        };

        let text = std::str::from_utf8(buffer.expose_secret()).map_err(|_| Error::Io {
            source: std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!("'{}' could not be converted to utf8", file_path.display()),
            ),
            path: Some(file_path.clone()),
        })?;

        SecretBox::new(Box::new(text.to_owned()))
    };

    let suffix = match matching_file.src.extension() {
        Some(extension) => format!(".{}", extension.to_string_lossy()),
        None => {
            let file_name = matching_file
                .src
                .file_name()
                .map_or("txt".to_owned(), |name| name.to_string_lossy().into_owned());
            format!(".{file_name}")
        }
    };

    // Open editor
    let ragers_editor = get_ragers_editor(ctx);

    let filename = format!(
        "edit {}:",
        file_path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("?")
    );
    let mut editor = inquire::Editor::new(&filename)
        .with_file_extension(&suffix)
        .with_predefined_text(raw_content.expose_secret());

    if let Some(editor_command) = &ragers_editor {
        editor = editor.with_editor_command(editor_command.as_os_str());
    }

    let new_content = SecretBox::new(Box::new(editor.prompt()?));

    let recipients_factory = RecipientsFactory::new(config);

    match is_encrypted {
        false => fs::write(file_path, new_content.expose_secret().as_bytes())
            .result_with_path(Some(file_path))?,
        true => {
            let encrypted_content = {
                let dyn_recipients = recipients_factory
                    .obtain_for_file(&matching_file, &mut ctx.stdin_guard.borrow_mut())?;
                let recipients = dyn_recipients.iter().map(|r| r.as_ref()).collect_vec();

                get_encrypted_content(
                    new_content.expose_secret().as_bytes(),
                    &recipients,
                    matching_file.use_armor_format,
                )
            }?;

            std::fs::write(&matching_file.out, &encrypted_content)
                .result_with_path(Some(&matching_file.out))?;
        }
    }

    Ok(())
}
