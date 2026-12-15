use std::cell::{OnceCell, RefCell};
use std::fs::read_to_string;
use std::str::FromStr;

use crate::cli::Cli;
use crate::error::ConfigError;
use ragers_core::config::{ConfigContent, ConfigFile, get_closest_config_path};

/// [Context] is a struct that contains all the necessary informations/data required when using the
/// CLI.
pub struct Context {
    pub cli: Cli,
    pub stdin_guard: RefCell<age::cli_common::StdinGuard>,
    config_cache: OnceCell<ConfigFile>,
}

impl Context {
    /// Create a new [`Context`] based on the clap's [Cli] instance. Context claims ownership over
    /// the [Cli] instance.
    pub fn new(cli: Cli) -> Self {
        Self {
            cli,
            stdin_guard: RefCell::new(age::cli_common::StdinGuard::new(false)),
            config_cache: OnceCell::new(),
        }
    }

    pub fn obtain_config(&self) -> Result<&ConfigFile, ConfigError> {
        if self.config_cache.get().is_none() {
            self.config_cache
                .set(self.create_config()?)
                .expect("config cache should not be initialized");
        }

        Ok(self
            .config_cache
            .get()
            .expect("config cache should be initialized"))
    }

    fn create_config(&self) -> Result<ConfigFile, ConfigError> {
        let config_path = {
            if let Some(custom_config_path) = &self.cli.config_path {
                custom_config_path.clone()
            } else {
                match get_closest_config_path(
                    &std::env::current_dir().expect("cannot obtain current directory"),
                )
                .map_err(ConfigError::UnableToExplore)?
                {
                    Some(path) => path,
                    None => return Err(ConfigError::NoConfigFileFound),
                }
            }
        };

        let config_content =
            read_to_string(&config_path).map_err(|err| ConfigError::UnreadableConfig {
                path: config_path.clone(),
                source: err,
            })?;

        let config_content = ConfigContent::from_str(&config_content)
            .map_err(|err| ConfigError::CoreConfigError(err, config_path.clone()))?;

        Ok(ConfigFile::new(&config_path, config_content))
    }
}
