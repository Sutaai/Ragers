use std::cell::{Ref, RefCell};
use std::fs::read_to_string;
use std::str::FromStr;

use crate::cli::Cli;
use crate::error::{ConfigError, Error};
use ragers_core::config::{ConfigContent, ConfigFile, get_closest_config_path};

/// [Context] is a struct that contains all the necessary informations/data required when using the
/// CLI.
pub struct Context {
    pub cli: Cli,
    pub stdin_guard: RefCell<age::cli_common::StdinGuard>,
    config_cache: RefCell<Option<ConfigFile>>,
}

impl<'config> Context {
    /// Create a new [`Context`] based on the clap's [Cli] instance and the read [ConfigFile].
    /// Context claims ownership over the [Cli] instance, but [ConfigFile] must remain in scope
    /// during the entire lifetime of this [Context] instance.
    pub fn new(cli: Cli) -> Result<Self, Error> {
        Ok(Self {
            cli,
            stdin_guard: RefCell::new(age::cli_common::StdinGuard::new(false)),
            config_cache: RefCell::new(None),
        })
    }

    pub fn obtain_config(&self) -> Result<Ref<'_, ConfigFile>, ConfigError> {
        let mut cache = self.config_cache.borrow_mut();

        if cache.is_none() {
            cache.replace(self.create_config()?);
        }

        drop(cache);

        Ok(Ref::map(self.config_cache.borrow(), |cache| {
            cache.as_ref().expect("config cache should be initialized")
        }))
    }

    fn create_config(&self) -> Result<ConfigFile, ConfigError> {
        let config_path = {
            if let Some(custom_config_path) = &self.cli.config_path {
                custom_config_path.clone()
            } else {
                match get_closest_config_path(
                    &std::env::current_dir().expect("cannot obtain current directory"),
                )
                .map_err(|err| ConfigError::UnableToExplore(err))?
                {
                    Some(path) => path,
                    None => return Err(ConfigError::NoConfigFileFound),
                }
            }
        };

        let config_content = read_to_string(&config_path)
            .map_err(|_| ConfigError::UnreadableConfig(config_path.clone()))?;

        let config_content = ConfigContent::from_str(&config_content)
            .map_err(|err| ConfigError::CoreConfigError(err, config_path.clone()))?;

        Ok(ConfigFile::new(&config_path, config_content))
    }
}
