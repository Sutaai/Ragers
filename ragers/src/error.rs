use std::path::PathBuf;

use ragers_core::config::ConfigError;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum RecipientsFactoryError {
    /// [`ConfigError::FactoryError`] is an error possibly raised by [`RecipientsFactory`] whenever
    /// the factory cannot fetch a recipient from the config file.
    #[error("could not obtain recipient: {0}")]
    RecipientError(String),

    /// This error is used by [`RecipientsFactory`] whenever it attempts to parse an age recipient.
    /// If age is unable to convert that recipient into a Rust struct,
    /// [`age::cli_common::ReadError`] could be raised and is caught by this error.
    #[error("while obtaining recipient, could not read information: {0}")]
    ReadError(#[from] age::cli_common::ReadError),

    /// Similar to [`ConfigError::FactoryReadError`], this error is specific to Io errors and it is
    /// impossible to obtain the recipient(s) string to parse.
    #[error("while obtaining recipient, io error: {0}")]
    IoError(#[from] std::io::Error),
}

#[derive(Debug, Error)]
pub enum DecryptionError {
    // #[error(transparent)]
    #[error("decryption error: {0}")]
    AgeDecrypt(#[from] age::DecryptError),
}

#[derive(Debug, Error)]
pub enum EncryptionError {
    // #[error(transparent)]
    #[error("encryption error: {0}")]
    AgeEncrypt(#[from] age::EncryptError),

    // Error returned by wrap_output for encryption
    #[error(transparent)]
    IO(#[from] std::io::Error),
}

#[derive(Error, Debug)]
pub enum CmdError {
    /// Returned when there are no files to process found in the config file
    #[error("no files to process, is it defined in your config file or already processed?")]
    NoFilesToProcess,

    /// Returned when there is an underlying issue with the config file
    #[error(transparent)]
    Config(#[from] ConfigError),

    /// Returned when the recipients factory has had an issue
    #[error(transparent)]
    RecipientsFactory(#[from] RecipientsFactoryError),

    #[error("decryption error: {0}")]
    DecryptionError(#[from] DecryptionError),

    #[error("encryption error: {0}")]
    EncryptionError(#[from] EncryptionError),

    #[error("Io error: {source}{}", fmt_io_path(path))]
    Io {
        source: std::io::Error,
        path: Option<PathBuf>,
    },

    /// Returned when the age library is unable to parse one of it's struct
    #[error("could not parse recipient or identity: {0}")]
    AgeReadError(#[from] age::cli_common::ReadError),

    #[error("{0}")]
    InquireError(#[from] inquire::InquireError),
}

fn fmt_io_path(path: &Option<PathBuf>) -> String {
    if let Some(p) = path {
        format!(" (at path: {})", p.display())
    } else {
        "".to_owned()
    }
}

pub trait WithPath<T> {
    fn result_with_path(self, path: Option<&PathBuf>) -> Result<T, CmdError>;
}

impl<T> WithPath<T> for std::io::Result<T> {
    fn result_with_path(self, path: Option<&PathBuf>) -> Result<T, CmdError> {
        self.map_err(|err| CmdError::Io {
            source: err,
            path: path.cloned(),
        })
    }
}
