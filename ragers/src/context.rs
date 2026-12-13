use std::cell::RefCell;
use std::fs::read_to_string;
use std::str::FromStr;

use crate::error::{CmdError, WithPath};
use crate::{cli::Cli, recipients_factory::RecipientsFactory};
use ragers_core::config::{ConfigContent, ConfigFile, get_closest_config_path};

/// [Context] is a struct that contains all the necessary informations/data required when using the
/// CLI.
pub struct Context<'config> {
    pub cli: Cli,
    pub stdin_guard: RefCell<age::cli_common::StdinGuard>,

    recipients_factory_cache: Option<RecipientsFactory<'config>>,
    config_cache: Option<ConfigFile>,
}

impl<'config> Context<'config> {
    /// Create a new [`Context`] based on the clap's [Cli] instance and the read [ConfigFile].
    /// Context claims ownership over the [Cli] instance, but [ConfigFile] must remain in scope
    /// during the entire lifetime of this [Context] instance.
    pub fn new(cli: Cli) -> Result<Self, CmdError> {
        Ok(Self {
            cli,
            stdin_guard: RefCell::new(age::cli_common::StdinGuard::new(false)),
            recipients_factory_cache: None,
            config_cache: None
        })
    }

    pub fn obtain_config(&self) -> Result<&ConfigFile, CmdError> {
        self.config_cache.get

        Ok(config)
    }wde

    fn create_config(&self) -> ConfigFile {
        let config_path = {
            if let Some(custom_config_path) = &self.cli.config_path {
                custom_config_path.clone()
            } else {
                match get_closest_config_path(&std::env::current_dir().result_with_path(None)?)
                    .result_with_path(None)?
                {
                    Some(path) => path,
                    None => {
                        return Err(CmdError::Io {
                            source: std::io::Error::new(
                                std::io::ErrorKind::NotFound,
                                "no config file found",
                            ),
                            path: None,
                        });
                    }
                }
            }
        };

        let config_content = read_to_string(&config_path).map_err(|err| CmdError::Io {
            source: err,
            path: Some(config_path.clone()),
        })?;

        let config_content = ConfigContent::from_str(&config_content)?;

        ConfigFile::new(&config_path, config_content)
    }
}
