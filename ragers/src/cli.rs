use std::{
    borrow::Borrow,
    io::{Read, Write},
    path::{Path, PathBuf},
};

use clap::{Args, Parser, Subcommand, ValueEnum};
use inquire::Confirm;
use itertools::Itertools;
use secrecy::{ExposeSecretMut, SecretBox};
use which::which;

use crate::{
    context::Context,
    error::{DecryptionError, EncryptionError},
};
use ragers_core::config::ProcessableFile;

mod decrypt;
mod edit;
mod encrypt;
mod genkey;
mod reencrypt;

mod integrations;

pub mod cmd {
    pub use super::decrypt::decrypt;
    pub use super::edit::edit;
    pub use super::encrypt::encrypt;
    pub use super::genkey::genkey;
    pub use super::reencrypt::reencrypt;

    pub mod integrations {
        pub use crate::cli::integrations::opentofu;
    }
}

#[derive(Parser)]
#[command(name = "ragers", version, about, next_line_help = true)]
pub struct Cli {
    #[arg(
        short = 'c',
        long = "config",
        action = clap::ArgAction::Set,
        global = true,
        env = "RAGERS_CONFIG",
        help = "Path the Ragers configuration file",
        value_hint = clap::ValueHint::FilePath,
        value_parser = clap::value_parser!(PathBuf),
        long_help = "Path the Ragers configuration file. This must specify a path to a YAML file that can be read as per Ragers's configuration standard. This config file is used to determine which and how are files are encrypted. Refer to documentation. If not provided, \".ragers.yaml\" and \".ragers.yml\" will be attempted as defaults, in this order."
    )]
    pub config_path: Option<PathBuf>,

    #[arg(
        short = 'e',
        long = "editor",
        action = clap::ArgAction::Set,
        global = true,
        required = false,
        env = "RAGERS_EDITOR",
        help = "Command or path pointing to an executable to open a file in",
        value_hint = clap::ValueHint::CommandString,
        long_help = "Command or path pointing to an executable to open a file in. This may contain arguments, but are not currently used."
    )]
    pub editor: Option<String>,

    #[arg(
        short = 'f',
        long = "on-failure",
        action = clap::ArgAction::Set,
        default_value = "ignore",
        value_enum,
        global = true,
        env = "RAGERS_ON_FAILURE",
        help = "Set how Ragers should behave when it fails to process a file during encryption/decryption",
        long_help = "Set how Ragers should behave when it fails to process a file during encryption/decryption"
    )]
    pub on_failure: FailurePolicy,

    #[arg(
        short = 'P',
        long = "no-prompt",
        action = clap::ArgAction::SetTrue,
        global = true,
        env = "RAGERS_NO_PROMPTS",
        help = "Automatically ignore prompt by accepting them",
        long_help = "Flag indicating if Ragers should ignore prompts made to the user. If passed, all prompts will automatically answered as if the user accepted. Certains commands may not be ran if prompting or manual user intervention is required."
    )]
    pub no_prompt: bool,

    #[command(subcommand)]
    pub command: Option<Commands>,
}

/// The Commands struct defines the available commands that can be ran in the CLI.
/// CLI parsing is done with [`clap`]. Advise is given to check its documentation when messing in
/// here.
#[derive(Subcommand)]
pub enum Commands {
    #[command(about = "Encrypt one, multiple or all files")]
    Encrypt {
        #[arg(
            help = "Path to file(s) to encrypt. If none are provided, all files defined in config will be encrypted.",
            long_help = "Optional path to one or multiple files to encrypt. If none are provided, all files defined in config will be encrypted. The identity is not used for encryption, only recipients defined for the file(s) will be used for encryption.",
            action = clap::ArgAction::Append,
            value_hint = clap::ValueHint::FilePath,
            value_parser = clap::value_parser!(PathBuf),
            required = false
        )]
        files: Option<Vec<PathBuf>>,

        #[command(flatten)]
        no_delete: NoDeleteArg,

        #[command(flatten)]
        dry_run: DryRunArg,
    },

    #[command(about = "Decrypt one, multiple or all files")]
    Decrypt {
        #[arg(
            help = "Path to file to decrypt. If none are provided, all files defined in config will be decrypted.",
            long_help = "Optional path to one or multiple files to decrypt. If none are provided, all files defined in config will be decrypted. Requires an identity to read to decrypt files. Files that cannot be decrypted are ignored.",
            action = clap::ArgAction::Append,
            value_hint = clap::ValueHint::FilePath,
            value_parser = clap::value_parser!(PathBuf),
            required = false
        )]
        files: Option<Vec<PathBuf>>,

        #[command(flatten)]
        identity: IdentityArg,

        #[command(flatten)]
        no_delete: NoDeleteArg,

        #[command(flatten)]
        dry_run: DryRunArg,
    },

    #[command(about = "Edit a file directly without manual decryption")]
    Edit {
        #[arg(
            help = "Path to file to edit.",
            long_help = "Path to the file to edit. This can either be an encrypted file or the original decrypted content. The file must be registered in the config file before using this command. If the given file is encrypted, the same decryption logic as the \"decrypt\" command, see its help to have more information.",
            action = clap::ArgAction::Set,
            value_hint = clap::ValueHint::FilePath,
            value_parser = clap::value_parser!(PathBuf),
            required = true
        )]
        file: PathBuf,

        #[command(flatten)]
        identity: IdentityArg,
    },

    #[command(
        about = "Re-encrypt all encrypted files to the recipients defined in config",
        visible_alias = "rotate"
    )]
    Reencrypt {
        #[command(flatten)]
        identity: IdentityArg,

        #[command(flatten)]
        dry_run: DryRunArg,
    },

    #[command(about = "Generate a new key pair (recipient/identity) to be used with age")]
    Genkey {
        #[arg(
            long,
            help = "Force creation of insecure non-resistant post-quantum key",
            long_help = "Force the creation of an insecure, non-resistant to post-quantum attacks, X25519 key, if used. You shouldn't use this flag.",
            action = clap::ArgAction::SetTrue
        )]
        use_dangerous_non_pq_key: bool,
    },

    #[command(about = "Integrations with other tools.")]
    Integration {
        #[command(subcommand)]
        integration: IntegrationCommands,
    },
}

/// Integrations with other tools. Each one is invoked by the tool it integrates with.
#[derive(Subcommand)]
pub enum IntegrationCommands {
    #[command(about = "Integration with OpenTofu. Mostly used for state/plan encryption.")]
    Opentofu {
        #[command(subcommand)]
        command: OpentofuCommands,
    },
}

/// Commands of the OpenTofu integration, implementing OpenTofu's external encryption method.
#[derive(Subcommand)]
pub enum OpentofuCommands {
    #[command(about = "Encrypt an OpenTofu payload")]
    Encrypt,

    #[command(about = "Decrypt an OpenTofu payload")]
    Decrypt {
        #[command(flatten)]
        identity: IdentityArg,
    },
}

/// The FailurePolicy defines how the user want Ragers to behave when it has failed to decrypt a
/// file.
#[derive(Clone, ValueEnum)]
pub enum FailurePolicy {
    /// Ignore when a file fails to be processed
    Ignore,
    /// Abort when a file fails to be processed
    Abort,
    /// Not implemented. Ignore when a file fails to be processed, and revert to previous files
    /// (atomic).
    AbortAtomic,
}

/// Optional arguments that can be used in commands when indicating whether to delete the source
/// (as-in source of information) files or not.
#[derive(Debug, Args)]
pub struct NoDeleteArg {
    #[arg(
        short = 'D',
        long = "no-delete",
        action = clap::ArgAction::SetTrue,
        env = "RAGERS_NO_DELETE",
        help = "Configure Ragers to not delete any file during file processing.",
        long_help = "Configure Ragers to not delete any file during file processing, leaving source untouched after being read."
    )]
    pub no_delete: bool,
}

/// Optional argument to list what a command would process, without writing or deleting anything.
#[derive(Debug, Args)]
pub struct DryRunArg {
    #[arg(
        long = "dry-run",
        action = clap::ArgAction::SetTrue,
        help = "List the files that would be processed, without writing or deleting anything",
        long_help = "List the files that would be processed, without writing or deleting anything. No prompt is shown."
    )]
    pub dry_run: bool,
}

/// Optional argument to indicate path to identities files (used mostly for decryption).
#[derive(Debug, Args)]
pub struct IdentityArg {
    #[arg(
        short = 'i',
        long = "identity-file",
        action = clap::ArgAction::Append,
        env = "RAGERS_IDENTITIES_FILE",
        default_value = None,
        help = "Paths to one or multiple identities file used to decrypt files. Repeat to use multiple.",
        value_hint = clap::ValueHint::FilePath,
        value_parser = clap::value_parser!(PathBuf),
        long_help = "Path to a file containing one or more private keys (age identities, or a single SSH private key) used to decrypt files. This flag may be repeated to supply multiple identities; all of them will be tried against every encrypted file.",
        required = false,
    )]
    pub identities_file: Option<Vec<PathBuf>>,
}

impl IdentityArg {
    /// Obtain the path to the identities files, based on the received arguments.
    /// If the user did not provide a value to this flag, then a default file (".identity") is
    /// picked, based on the config file path.
    pub fn path_to_identities(&self, config_base_path: &Path) -> Vec<PathBuf> {
        match &self.identities_file {
            None => {
                vec![config_base_path.join(".identity")]
            }
            Some(paths) => paths.clone(),
        }
    }
}

/// Attempt to decrypt an encrypted content buffer.
///
/// This is a wrapper around [`age`]'s decryption logic, allowing multiple identities to be used
/// for the decryption process.
/// In the case the decryption could have not been completed, [`DecryptionError`] is returned.
/// The decrypted content is wrapped in a [`SecretBox`] so it is zeroized once dropped.
fn get_decrypted_content(
    encrypted_content: &[u8],
    identities: &[&dyn age::Identity],
) -> Result<SecretBox<Vec<u8>>, DecryptionError> {
    let mut decrypted_content = SecretBox::new(Box::new(Vec::new()));

    // ArmoredReader can both read ASCII and binary formats, no need to check ourselves.
    let decryptor =
        age::Decryptor::new_buffered(age::armor::ArmoredReader::new(encrypted_content))?;

    // Write the decrypted content to `decrypted_content`.
    let mut decryptor_stream = decryptor.decrypt(identities.iter().copied())?;
    decryptor_stream.read_to_end(decrypted_content.expose_secret_mut())?;

    Ok(decrypted_content)
}

/// Attempt to encrypted a raw content buffer.
///
/// This is a wrapper around [`age`]'s encryption logic, allowing encryption using multiple
/// recipients and to select the according format.
/// In the case the decryption could have not been completed, [`EncryptionError`] is returned.
fn get_encrypted_content(
    raw_content: &[u8],
    recipients: &[&dyn age::Recipient],
    use_armor_format: bool,
) -> Result<Vec<u8>, EncryptionError> {
    let mut encrypted_content: Vec<u8> = Vec::new();
    let format = match use_armor_format {
        false => age::armor::Format::Binary,
        true => age::armor::Format::AsciiArmor,
    };

    let encryptor = age::Encryptor::with_recipients(recipients.iter().copied())?;

    let mut encrypt_stream = encryptor.wrap_output(age::armor::ArmoredWriter::wrap_output(
        &mut encrypted_content,
        format,
    )?)?;
    encrypt_stream.write_all(raw_content)?;
    encrypt_stream.finish().and_then(|armor| armor.finish())?;

    Ok(encrypted_content)
}

/// Simple enum to easily represent if we are either encrypting or decrypting. Used by
/// [confirm_action] only.
enum Action {
    Encryption,
    Decryption,
    Reencryption,
}

/// Reusable wrapper to request the user if they are confirming their action.
/// This output a list of files that will be processed, request a yes or no from the user, and
/// return the value to the caller, in which they decide what to do next.
fn confirm_action<F: Borrow<ProcessableFile>>(files: &[F], action: Action) -> bool {
    let files_displayed: String = files
        .iter()
        .map(|path| match action {
            Action::Encryption => format!("\t- {}", path.borrow().src.display()),
            Action::Decryption | Action::Reencryption => {
                format!("\t- {}", path.borrow().out.display())
            }
        })
        .join("\n");

    let confirm_str = match action {
        Action::Encryption => {
            format!(
                "There are {} files to encrypt:\n{}\nProceed?",
                files.len(),
                files_displayed
            )
        }
        Action::Decryption => {
            format!(
                "There are {} files to decrypt:\n{}\nProceed?",
                files.len(),
                files_displayed
            )
        }
        Action::Reencryption => {
            format!(
                "There are {} files to re-encrypt:\n{}\nProceed?",
                files.len(),
                files_displayed
            )
        }
    };

    Confirm::new(&confirm_str)
        .with_default(true)
        .prompt()
        .expect("couldn't prompt to user")
}

/// Attempt to read identities from files. Wrapper around [`age::cli_common::read_identities`] to
/// reused a stdin_guard from context and avoid rewriting logic.
///
/// # Warning
///
/// This function called for a mutable borrow from [`Context::stdin_guard`]. There shall be no
/// other mutable borrow made before in order for this function to work. Drop borrow if needed.
fn get_identities(
    ctx: &Context,
    identity_files: &[PathBuf],
) -> Result<Vec<Box<dyn age::Identity>>, age::cli_common::ReadError> {
    let mut stdin_guard = ctx.stdin_guard.borrow_mut();
    let filenames = identity_files
        .iter()
        .map(|item| item.to_string_lossy().to_string())
        .collect::<Vec<String>>();

    let dyn_identities = age::cli_common::read_identities(filenames, None, &mut stdin_guard)?;

    Ok(dyn_identities)
}

/// Convert a str representation of a command into a tuple of two elements:
/// - Path to the binary
/// - Additionnal arguments, if any
///
/// While possible, the function shall not panic as long as it is checked that the str is not
/// empty.
fn convert_str_to_cmd(cmd_str: &str) -> (PathBuf, Vec<String>) {
    let mut args = cmd_str.split_ascii_whitespace();

    (
        args.next().unwrap().into(),
        args.map(String::from).collect(),
    )
}

/// Get the path to the ragers editor from the `RAGERS_EDITOR` environment variable, if set.
///
/// Returns `None` if the variable is not set or is empty.
/// In the case that the editor binary path can not be found, `None` is returned and a warning is
/// printed to alert the user.
fn get_ragers_editor(ctx: &Context) -> Option<PathBuf> {
    let editor = ctx.cli.editor.clone()?;

    let (cmd, _) = convert_str_to_cmd(&editor);

    which(cmd).inspect_err(|&err| {
        if err == which::Error::CannotFindBinaryPath {
            eprintln!("warning: cannot find path to binary for '{editor}'. attempting to use your default editor")
        }
    }).ok()
}
