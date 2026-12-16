use std::path::PathBuf;

use ragers_core::config::ConfigError as CoreConfigError;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum RecipientsFactoryError {
    /// [`ConfigError::FactoryError`] is an error possibly raised by [`RecipientsFactory`] whenever
    /// the factory cannot fetch a recipient from the config file.
    #[error("could not obtain recipient: {0}")]
    Recipient(String),

    /// This error is used by [`RecipientsFactory`] whenever it attempts to parse an age recipient.
    /// If age is unable to convert that recipient into a Rust struct,
    /// [`age::cli_common::ReadError`] could be raised and is caught by this error.
    #[error("while obtaining recipient, could not read information: {0}")]
    Read(#[from] age::cli_common::ReadError),

    /// Similar to [`ConfigError::FactoryReadError`], this error is specific to Io errors and it is
    /// impossible to obtain the recipient(s) string to parse.
    #[error("while obtaining recipient, io error: {0}")]
    Io(#[from] std::io::Error),
}

#[derive(Debug, Error)]
pub enum DecryptionError {
    #[error("decryption error: {0}")]
    AgeDecrypt(#[from] age::DecryptError),

    #[error("cannot decrypt with io error: {0}")]
    Io(#[from] std::io::Error),
}

/// Error used by [`context::get_encrypted_content`].
#[derive(Debug, Error)]
pub enum EncryptionError {
    #[error("encryption error: {0}")]
    AgeEncrypt(#[from] age::EncryptError),

    #[error("cannot encrypt with io error: {0}")]
    Io(#[from] std::io::Error),
}

/// Base struct for all config file related errors
#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("no config file found")]
    NoConfigFileFound,

    #[error("unable to explorer folders to find config file: {0}")]
    UnableToExplore(#[from] std::io::Error),

    /// Config file was found, but could not be opened/read
    #[error("could not read config file (located at {path}): {source}")]
    UnreadableConfig {
        path: std::path::PathBuf,
        source: std::io::Error,
    },

    #[error("cannot build config: {0} (config file: {1})")]
    Core(CoreConfigError, std::path::PathBuf),
}

#[derive(Error, Debug)]
pub enum Error {
    /// Returned when there are no files to process found in the config file
    #[error("no files to process, is it defined in your config file or already processed?")]
    NoFilesToProcess,

    /// An error that is to be returned when a logic requires user's prompting, but the user has
    /// passed "--no-prompt"
    #[error("prompting is required, but \"--no-prompt\" has been used")]
    PromptingRequiredWithNoPrompt,

    /// Returned when there is an underlying issue with the config file
    #[error(transparent)]
    Config(#[from] ConfigError),

    /// Returned when the recipients factory has had an issue
    #[error(transparent)]
    RecipientsFactory(#[from] RecipientsFactoryError),

    #[error("decryption error: {0}")]
    Decryption(#[from] DecryptionError),

    #[error("encryption error: {0}")]
    Encryption(#[from] EncryptionError),

    #[error("Io error: {source}{}", fmt_io_path(path))]
    Io {
        source: std::io::Error,
        path: Option<PathBuf>,
    },

    /// Returned when the age library is unable to parse one of it's struct
    #[error("could not parse recipient or identity: {0}")]
    AgeRead(#[from] age::cli_common::ReadError),

    #[error("{0}")]
    Inquire(#[from] inquire::InquireError),
}

fn fmt_io_path(path: &Option<PathBuf>) -> String {
    if let Some(p) = path {
        format!(" (at path: {})", p.display())
    } else {
        "".to_owned()
    }
}

pub trait WithPath<T> {
    fn result_with_path(self, path: Option<&PathBuf>) -> Result<T, Error>;
}

impl<T> WithPath<T> for std::io::Result<T> {
    fn result_with_path(self, path: Option<&PathBuf>) -> Result<T, Error> {
        self.map_err(|err| Error::Io {
            source: err,
            path: path.cloned(),
        })
    }
}
