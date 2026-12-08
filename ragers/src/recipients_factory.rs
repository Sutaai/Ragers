use std::{cell::RefCell, collections::HashMap, path::PathBuf, rc::Rc};

use age::cli_common::read_recipients;
use ragers_core::config::{
    AliasKind, ConfigContentRecipients, ConfigFile, ProcessableFile, get_alias_kind,
};

use crate::error::RecipientsFactoryError;

/// Convert a recipients file to a list of recipients.
///
/// This function will convert a recipients file by reading it to a list of supported
/// recipients that may be used.
fn read_recipients_file(file: &PathBuf) -> Result<Vec<String>, std::io::Error> {
    let mut found_recipients: Vec<String> = Vec::new();

    let content = std::fs::read_to_string(file)?;
    for line in content.lines() {
        let line = line.trim();

        if line.is_empty() || line.starts_with("#") {
            continue;
        }

        found_recipients.push(line.to_owned());
    }

    Ok(found_recipients)
}

/// The [`RecipientsFactory`] implement logic for looking up recipients and returning their
/// according [`age::Recipient`] struct.
///
/// [`RecipientsFactory`] is the entrypoint for managing recipients in all kind of ways throughout
/// an application's lifetime, mostly handling parsing and caching.
///
/// Caching is done to avoid re-parsing a known recipient that has already been parsed.
/// The cache has an infinite longevity and none of its element ever dies. This is an
/// assumed implementation as it is assumed the impact is not severe enough in the usage of the
/// tool to be an issue.
pub struct RecipientsFactory<'config> {
    /// Path to the config file
    config_base_path: PathBuf,
    /// Recipients part of the config file.
    config_recipients: &'config ConfigContentRecipients,
    /// Cache containing age direct recipients. Key: age recipient as string.
    /// Value: struct [`age::Recipient`]
    age_recipients_cache: RefCell<HashMap<String, Rc<dyn age::Recipient>>>,
}

impl<'config> RecipientsFactory<'config> {
    /// Return a new instance of [`RecipientsFactory`].
    ///
    /// `config_base_path` must point to the folder where the config file is contained. This is
    /// used in the case a recipients file must be read.
    pub fn new(config: &'config ConfigFile) -> Self {
        Self {
            config_base_path: config.base_path.to_path_buf(),
            config_recipients: &config.content.recipients,
            age_recipients_cache: RefCell::new(HashMap::new()),
        }
    }

    /// Obtain a recipient from the factory if cached and return an ownable reference.
    /// In the potential case that this recipient is not stored in cache, it is attempted to be
    /// parsed an as [`age::Recipient`]. If parsed successfully, it is then cached and returned.
    ///
    /// If unable to be parsed correctly, then [`age::cli_common::ReadError`] is returned as [Err].
    fn get_or_store_recipient(
        &self,
        age_recipient_str: &str,
        stdin_guard: &mut age::cli_common::StdinGuard,
    ) -> Result<Rc<dyn age::Recipient>, age::cli_common::ReadError> {
        let mut cache = self.age_recipients_cache.borrow_mut();

        if let Some(recipient) = cache.get(age_recipient_str) {
            return Ok(Rc::clone(recipient));
        }

        let parsed_recipient = read_recipients(
            vec![age_recipient_str.to_owned()],
            vec![],
            vec![],
            None,
            stdin_guard,
        )?
        .into_iter()
        .next()
        .ok_or_else(|| {
            age::cli_common::ReadError::InvalidRecipient(age_recipient_str.to_owned())
        })?;
        let rc_recipient: Rc<dyn age::Recipient + Send> = Rc::from(parsed_recipient);

        cache.insert(age_recipient_str.to_owned(), rc_recipient);

        let age_recipient = Rc::clone(cache.get(age_recipient_str).unwrap_or_else(|| {
            panic!("expected {age_recipient_str} to exist in factory cache, but nothing was found")
        }));

        Ok(age_recipient)
    }

    /// Obtain a direct recipient based on its key defined in the config (alias).
    fn direct_recipient(
        &self,
        config_key: &str,
        stdin_guard: &mut age::cli_common::StdinGuard,
    ) -> Result<Rc<dyn age::Recipient>, RecipientsFactoryError> {
        let age_recipient_str = self
            .config_recipients
            .direct
            .get(config_key)
            .ok_or_else(|| {
                RecipientsFactoryError::RecipientError(format!(
                    "direct recipient `{config_key}` not found"
                ))
            })?;

        let age_recipient = self.get_or_store_recipient(age_recipient_str, stdin_guard)?;

        Ok(age_recipient)
    }

    /// Obtain a list of recipients based on the defining group key defined in the config (alias).
    fn group(
        &self,
        config_key: &str,
        stdin_guard: &mut age::cli_common::StdinGuard,
    ) -> Result<Vec<Rc<dyn age::Recipient>>, RecipientsFactoryError> {
        let mut parsed_recipients = Vec::new();

        let group = self
            .config_recipients
            .groups
            .get(config_key)
            .ok_or_else(|| {
                RecipientsFactoryError::RecipientError(format!("group `{config_key}` not found"))
            })?;

        for recipient_reference_key in group {
            let recipient = self.direct_recipient(recipient_reference_key, stdin_guard)?;
            parsed_recipients.push(recipient);
        }

        Ok(parsed_recipients)
    }

    /// Obtain a list of recipients based on their presence in a recipients file, based on key
    /// defined in the config (alias).
    fn file(
        &self,
        config_key: &str,
        stdin_guard: &mut age::cli_common::StdinGuard,
    ) -> Result<Vec<Rc<dyn age::Recipient>>, RecipientsFactoryError> {
        let mut parsed_recipients = Vec::new();

        let file_path = self
            .config_recipients
            .files
            .get(config_key)
            .ok_or_else(|| {
                RecipientsFactoryError::RecipientError(format!(
                    "recipients file `{config_key}` not found"
                ))
            })?;

        // Note: This could use some extra optimization to avoid reading the file each iteration
        let file_content = read_recipients_file(&self.config_base_path.join(file_path))?;

        for age_recipient_str in &file_content {
            let recipient = self.get_or_store_recipient(age_recipient_str, stdin_guard)?;
            parsed_recipients.push(recipient);
        }

        Ok(parsed_recipients)
    }

    /// Obtain a list of recipients, based on an alias. This will determine the alias's scope and
    /// return the corresponding recipients.
    pub fn obtain_for_alias(
        &self,
        alias: &str,
        stdin_guard: &mut age::cli_common::StdinGuard,
    ) -> Result<Vec<Rc<dyn age::Recipient>>, RecipientsFactoryError> {
        let recipients = match get_alias_kind(alias) {
            AliasKind::Group(key) => self.group(&key, stdin_guard)?,
            AliasKind::RecipientsFile(key) => self.file(&key, stdin_guard)?,
            AliasKind::DirectRecipient(key) => {
                let recipient = self.direct_recipient(&key, stdin_guard)?;
                vec![recipient]
            }
        };

        Ok(recipients)
    }

    /// Obtain a list of recipients for a given [`ProcessableFile`].
    pub fn obtain_for_file(
        &self,
        config_file: &ProcessableFile,
        stdin_guard: &mut age::cli_common::StdinGuard,
    ) -> Result<Vec<Rc<dyn age::Recipient>>, RecipientsFactoryError> {
        let mut fetched_recipients = Vec::new();

        for alias in &config_file.recipients {
            let recipients = self.obtain_for_alias(alias, stdin_guard)?;
            fetched_recipients.extend(recipients);
        }

        Ok(fetched_recipients)
    }
}

#[cfg(test)]
mod tests {
    use tempfile::TempDir;

    use super::*;

    /// Helper method to create a fake/temporary recipients file.
    fn setup_recipients_file(content: &str) -> (TempDir, PathBuf) {
        let temp_dir = tempfile::tempdir().expect("could not create tempdir");
        let dir_path = temp_dir.path();
        let file = dir_path.join("recipients.txt");

        std::fs::write(&file, content).expect("could not write to recipients file1");

        (temp_dir, file)
    }

    #[test]
    /// Test [`read_recipients_file`]: Ensure it can read a file properly
    fn test_read_recipients_file() {
        let recipient = "age1tjeyws90hgr9gjp822u9lfd8a5qsjgm5jcxpevx99e6a9u74yf9syjdp3g";

        let (_temp_dir, file) = setup_recipients_file(recipient);

        let content = read_recipients_file(&file).expect("must be able to read file");

        assert_eq!(vec![recipient], content)
    }

    #[test]
    /// Test [`read_recipients_file`]: Ensure it can read a file properly, if there are lines to
    /// ignore.
    fn test_read_recipients_file_ignore_line() {
        let recipients = vec![
            "age1tjeyws90hgr9gjp822u9lfd8a5qsjgm5jcxpevx99e6a9u74yf9syjdp3g",
            "age1pdsx9sk7mqrs450g5jdpt0xdzltlmnetzkr84spae3pvlvdxpc6q8lwrzz",
            "age1tlga6vu2eyf8y6r2fc8zcq3p2s5kznxgnv3y3e0wdpg8l0yjjd6qt948x8",
        ];
        let mut recipients_comment = recipients.clone();
        recipients_comment.insert(1, "# This is a comment");
        recipients_comment.insert(3, "");
        let content = recipients_comment.join("\n");

        let (_temp_dir, file) = setup_recipients_file(&content);

        let content = read_recipients_file(&file).expect("must be able to read file");

        assert_eq!(recipients, content)
    }
}
