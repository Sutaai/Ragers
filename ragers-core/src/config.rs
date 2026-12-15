use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::str::FromStr;

use glob::{GlobError, glob};
use serde::{Deserialize, Serialize};
use thiserror::Error;

/// List of usable character to make up a glob pattern
const GLOB_META_CHARS: [char; 3] = ['*', '?', '['];

/// Names of the default config file that Ragers should look for.
const CONFIG_FILE_NAMES: [&str; 2] = [".ragers.yaml", ".ragers.yml"];

#[derive(Error, Debug)]
pub enum ConfigError {
    /// A [BuildError] is threw whenever it is impossible for Ragers to create the
    /// config struct and load it into Rust code. Considering this error, it should be impossible
    /// to continue forward if the config cannot be loaded. In ragers-core, there will be no other
    /// way attempted to load the config than by using [`ConfigContent::from_str`], which attempt
    /// to deserialize
    #[error("could not build config: {0}")]
    BuildError(#[from] serde_saphyr::Error),

    #[error("invalid glob: {0}")]
    InvalidGlob(#[from] GlobError),

    /// [InvalidSrc] represent an error hwhenever a source path has been given, but
    /// is invalid as per Ragers's rules.
    #[error("invalid source path: {0}")]
    InvalidSrc(String),

    /// [InvalidOut] represent an error hwhenever an output path has been given, but
    /// is invalid as per Ragers's rules.
    #[error("invalid output path: {0}")]
    InvalidOut(String),
}

/// Obtain a path to a config file that can be found starting from `working_dir` and up to the
/// filesystem's root. If multiples are to be expected in different folders, only the file the
/// closest to the current working directory is returned.
///
/// Existence is checked, and if a path is returned, can safely be read.
///
/// In the case that no config file seems to exist, [None] in [Ok] is returned.
pub fn get_closest_config_path(working_dir: &Path) -> Result<Option<PathBuf>, std::io::Error> {
    let all_directories = working_dir.ancestors();

    for dir in all_directories {
        for name in CONFIG_FILE_NAMES {
            let potential_file = dir.join(name);

            if potential_file.is_file() {
                return Ok(Some(potential_file));
            }
        }
    }

    Ok(None)
}

/// Struct representation of the Ragers config file. Used for deserialization.
#[derive(Debug, Serialize, Deserialize)]
pub struct ConfigContent {
    /// A list of pre-defined recipients
    pub recipients: ConfigContentRecipients,
    #[serde(default)]
    pub policies: ConfigPolicies,
    /// A list of files to encrypt
    #[serde(default)]
    pub files: Vec<ConfigContentFile>,
}

impl FromStr for ConfigContent {
    type Err = ConfigError;

    /// Creates a new instance of [`ConfigContent`] by reading `content`.
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        serde_saphyr::from_str(s).map_err(ConfigError::from)
    }
}

/// Struct representation of definable policies
#[derive(Default, Debug, Serialize, Deserialize)]
pub struct ConfigPolicies {
    /// Define how files should be formatted by default. If not set, default to files.[].armor's
    /// default. If set, takes priority if files.[].armor is not set.
    #[serde(default)]
    pub armor: Option<bool>,
}

/// Struct representation of recipients definition in the config file. Part of [`ConfigContent`].
#[derive(Debug, Serialize, Deserialize)]
pub struct ConfigContentRecipients {
    /// A list of recipients that may be used to encrypt and/or decrypt files
    #[serde(flatten, rename = "recipients")]
    pub direct: HashMap<String, String>,
    /// A list of groups
    #[serde(default)]
    pub groups: HashMap<String, Vec<String>>,
    /// A list of recipients files. These files holds a list of public keys.
    #[serde(default)]
    pub files: HashMap<String, PathBuf>,
}

/// Struct representation of files (to encrypt/decrypt) definition in the config file. Part of
/// [`ConfigContent`].
#[derive(Debug, Serialize, Deserialize)]
pub struct ConfigContentFile {
    /// The path of the unencrypted file source
    pub src: String,
    /// The path to the encrypted file output
    pub out: Option<String>,
    /// The recipients of the file
    pub recipients: Vec<String>,
    /// Should this file be armored?
    #[serde(default)]
    pub armor: Option<bool>,
}

#[derive(Debug)]
pub struct ConfigFile {
    /// The path to the config file.
    pub path: PathBuf,
    /// Parent path of `path`. This exists in order to avoid having to recheck for parent's
    /// optional possibility.
    pub base_path: PathBuf,
    /// The deserialized content of the config file.
    pub content: ConfigContent,
}

impl ConfigFile {
    /// Create a new [`ConfigFile`] instance.
    ///
    /// `config_path` must be a path that points to the config file directly.
    /// `content` must be a [`ConfigContent`] instance that this struct will take over ownership.
    pub fn new(config_path: &Path, content: ConfigContent) -> Self {
        Self {
            path: config_path.to_path_buf(),
            base_path: config_path
                .parent()
                .expect("config file path should have a parent")
                .to_path_buf(),
            content,
        }
    }
}

/// A [ProcessableFile] represent a file that can be processed to be either encrypted or decrypted.
/// It is a standalone struct that contains all information required in order to complete
/// processing without any additional infos.
///
/// In contrast to [`ConfigContentFile`], this type is ready for code execution and does not
/// represent the content of the config file as data has been prepared and may have been virtually
/// modified for further use.
pub struct ProcessableFile {
    /// Source of the file to process (decrypted content)
    pub src: PathBuf,
    /// Output of processed file (encrypted content)
    pub out: PathBuf,
    /// Recipients that have the ability to decrypt this file
    pub recipients: Vec<String>,
    /// Indicate if the file should be encrypted in armor format.
    pub use_armor_format: bool,
}

impl ProcessableFile {
    /// Creates a new [`ProcessableFile`] instance.
    pub fn new(
        source_path: &Path,
        output_path: &Path,
        recipients: &[String],
        use_armor_format: &bool,
    ) -> Self {
        Self {
            src: source_path.to_path_buf(),
            out: output_path.to_path_buf(),
            recipients: recipients.to_vec(),
            use_armor_format: *use_armor_format,
        }
    }

    /// Create a new [`ProcessableFile`] in the case that the defined out path is a glob path.
    pub fn new_with_glob_path(
        defined_file: &ConfigContentFile,
        full_src_str: &str,
        initial_glob_pattern: glob::Paths,
        default_armor_policy: &Option<bool>,
    ) -> Result<Vec<ProcessableFile>, ConfigError> {
        let mut processable_files = Vec::new();

        let extension = defined_file.out.clone().unwrap_or("age".to_string());
        let armor = defined_file
            .armor
            .unwrap_or(default_armor_policy.unwrap_or(false));

        // Look for src entries first
        for entry in initial_glob_pattern {
            let path = entry?;

            let processable_file = ProcessableFile::new(
                &path,
                &path.with_added_extension(&extension),
                &defined_file.recipients,
                &armor,
            );
            processable_files.push(processable_file);
        }

        // Then for out entries
        let full_out_str = format!("{full_src_str}.{extension}");

        for entry in glob(&full_out_str).map_err(|_| {
            ConfigError::InvalidOut(format!("while checking for output entries: {full_out_str}"))
        })? {
            let path = entry?;

            // For source file, remove the extension from the filename
            let out_complete_extension = path
                .extension()
                .expect("path should have an extension as per ragers logic")
                .to_string_lossy();
            let str_complete_extension = out_complete_extension
                .strip_suffix(&extension)
                .unwrap_or_else(|| panic!("path should end with {extension}"));

            let processable_file = ProcessableFile::new(
                &path.with_extension(str_complete_extension),
                &path,
                &defined_file.recipients,
                &armor,
            );

            processable_files.push(processable_file);
        }

        Ok(processable_files)
    }

    /// Create a new [`ProcessableFile`] in the case that the defined out path is a direct path.
    pub fn new_with_direct_path(
        config: &ConfigFile,
        defined_file: &ConfigContentFile,
    ) -> Result<ProcessableFile, ConfigError> {
        let src_path = &config.base_path.join(&defined_file.src);

        let out_path = match &defined_file.out {
            Some(path_str) => PathBuf::from_str(path_str)
                .map_err(|_| ConfigError::InvalidOut(path_str.clone()))?,
            None => src_path.with_added_extension("age"),
        };

        let armor = defined_file
            .armor
            .unwrap_or(config.content.policies.armor.unwrap_or(false));

        Ok(ProcessableFile::new(
            src_path,
            &out_path,
            &defined_file.recipients,
            &armor,
        ))
    }
}

/// Indicate what kind of alias this is refering to.
///
/// The value will be the alias, minus the prefix scope, if any.
#[derive(Debug, Eq, PartialEq)]
pub enum AliasKind {
    DirectRecipient(String),
    RecipientsFile(String),
    Group(String),
}

/// Obtain the kind of alias a string refers to. This can be used to obtain the corresponding
/// recipient(s) in a config file.
///
/// See [`AliasKind`] for the existing aliases.
pub fn get_alias_kind(alias: &str) -> AliasKind {
    if let Some(stripped) = alias.strip_prefix("file:") {
        AliasKind::RecipientsFile(stripped.to_owned())
    } else if let Some(stripped) = alias.strip_prefix("group:") {
        AliasKind::Group(stripped.to_owned())
    } else {
        AliasKind::DirectRecipient(alias.to_owned())
    }
}

/// Attempt to check if a given string `source` can and should be interpreted as a glob pattern.
///
/// The reason this function exists is that a literal path can be interpreted as a glob, thus
/// resulting in always checking a path as a glob pattern in [`get_processable_files`]. This isn't
/// a desired outcome, as there's special logic for singular paths.
fn attempt_convert_into_glob(source: &str) -> Result<Option<glob::Paths>, glob::PatternError> {
    if source.contains(GLOB_META_CHARS) {
        glob(source).map(Some)
    } else {
        Ok(None)
    }
}

/// Obtain a list of processable files based on the files set in a config file.
pub fn get_processable_files(config: &ConfigFile) -> Result<Vec<ProcessableFile>, ConfigError> {
    let mut processable_files = Vec::new();

    for file in &config.content.files {
        let full_src_str = config
            .base_path
            .join(&file.src)
            .to_str()
            .expect("unable to convert full source path into string")
            .to_owned();

        if let Some(glob_pattern) = attempt_convert_into_glob(&full_src_str)
            .map_err(|_| ConfigError::InvalidSrc(file.src.clone()))?
        {
            processable_files.extend(ProcessableFile::new_with_glob_path(
                file,
                &full_src_str,
                glob_pattern,
                &config.content.policies.armor,
            )?);
        } else {
            processable_files.push(ProcessableFile::new_with_direct_path(config, file)?);
        }
    }

    Ok(processable_files)
}

#[cfg(test)]
mod tests {
    use super::{AliasKind, attempt_convert_into_glob, get_alias_kind};

    #[test]
    /// Test [`get_alias_kind`]: Ensure correct aliases are returned
    fn test_get_alias_kind() {
        assert_eq!(
            get_alias_kind("direct"),
            AliasKind::DirectRecipient("direct".to_string())
        );

        assert_eq!(
            get_alias_kind("group:group"),
            AliasKind::Group("group".to_string())
        );

        assert_eq!(
            get_alias_kind("file:path"),
            AliasKind::RecipientsFile("path".to_string())
        );

        assert_eq!(
            get_alias_kind("invalid:direct"),
            AliasKind::DirectRecipient("invalid:direct".to_string())
        );
    }

    #[test]
    /// Test [`attempt_convert_into_glob`]: Tests various glob patterns and "normal" paths to
    /// ensure that the function will only return the confirmation of a glob pattern when expected.
    fn test_attempt_convert_into_glob() {
        // I just picked random patterns on a website xP
        let globs = vec![
            "*.txt",
            "src/*.js",
            "test-*.log.*",
            "src/**/*.js",
            "*",
            "**/config.json",
            "test-??.log",
            "log-202?-*.txt",
            "file[123].txt",
            "log-[0-9].txt",
            "file[a-z].js",
            "[!.]*.txt",
            "*.{js,ts,jsx}",
            "{src,test,lib}/**/*.js",
            "{src,test}/{unit,integration}/*.js",
            "file?(s).txt",
            "readme?(.md)",
            "+(test)-*.js",
        ];

        for glob in globs {
            assert!(
                attempt_convert_into_glob(glob)
                    .expect("pattern issue")
                    .is_some()
            )
        }

        // More normal paths...
        let paths = vec![
            "test.txt",
            "file.rs",
            "subdir/file.rs",
            "tests/",
            "files.txt",
            "/something/more/absolute",
            "/something/more/absolute.txt",
            "C:\\Did\\Anyone\\Mention",
            "C:\\Absolute\\Paths.txt",
        ];

        for glob in paths {
            assert!(
                attempt_convert_into_glob(glob)
                    .expect("pattern issue")
                    .is_none()
            )
        }
    }
}
