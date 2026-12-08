use std::cell::RefCell;

use crate::error::CmdError;
use crate::{cli::Cli, recipients_factory::RecipientsFactory};
use ragers_core::config::ConfigFile;

/// [Context] is a struct that contains all the necessary informations/data required when using the
/// CLI.
pub struct Context<'config> {
    pub cli: Cli,
    pub config: &'config ConfigFile,
    pub recipients_factory: RecipientsFactory<'config>,
    pub stdin_guard: RefCell<age::cli_common::StdinGuard>,
}

impl<'config> Context<'config> {
    /// Create a new [`Context`] based on the clap's [Cli] instance and the read [ConfigFile].
    /// Context claims ownership over the [Cli] instance, but [ConfigFile] must remain in scope
    /// during the entire lifetime of this [Context] instance.
    pub fn new(cli: Cli, config: &'config ConfigFile) -> Result<Self, CmdError> {
        let recipients_factory = RecipientsFactory::new(config);

        Ok(Self {
            cli,
            config,
            recipients_factory,
            stdin_guard: RefCell::new(age::cli_common::StdinGuard::new(false)),
        })
    }
}
