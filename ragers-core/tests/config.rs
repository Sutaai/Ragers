mod common;

use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    str::FromStr,
};

use ragers_core::config::{
    ConfigContent, ConfigContentFile, ConfigContentRecipients, ConfigFile, ConfigPolicies,
    ProcessableFile, get_closest_config_path, get_processable_files,
};
use same_file::is_same_file;
use tempfile::TempDir;

use crate::common::User;

/// Create a basic default [ConfigContent] schema, with `user` as the recipient.
fn basic_schema(user: &User) -> ConfigContent {
    ConfigContent {
        recipients: ConfigContentRecipients {
            direct: HashMap::from([(user.alias.clone(), user.key.clone())]),
            groups: HashMap::new(),
            files: HashMap::new(),
        },
        policies: ConfigPolicies::default(),
        files: vec![
            ConfigContentFile {
                src: "single.tmp".to_string(),
                out: Some("single.tmp.age".to_string()),
                recipients: vec![user.alias.clone()],
                armor: None,
            },
            ConfigContentFile {
                src: "armored.tmp".to_string(),
                out: Some("armored.tmp.age".to_string()),
                recipients: vec![user.alias.clone()],
                armor: Some(true),
            },
        ],
    }
}

/// Write a `schema` inside a fake/temporary config file that is valid during testing.
///
/// If `schema` is `None`, then a default is build with user `user` (See [User::default]).
fn temp_config(schema: Option<&ConfigContent>) -> (TempDir, PathBuf) {
    let final_schema = match schema {
        Some(schema) => schema,
        None => &basic_schema(&User::default()),
    };

    let str_content = serde_saphyr::to_string(final_schema).unwrap();

    let temp_dir = tempfile::tempdir().unwrap();
    let file = temp_dir.path().join(".ragers.yaml");

    std::fs::write(&file, str_content).unwrap();

    (temp_dir, file)
}

/// Create a file `relative` inside `base`, along with its parent folders.
fn touch(base: &Path, relative: &str) {
    let file = base.join(relative);
    std::fs::create_dir_all(file.parent().expect("file should have a parent"))
        .expect("could not create folders");
    std::fs::write(file, "").expect("could not create file");
}

/// Obtain the processable files of a config made of `files`, located in `base`.
fn processable_files(base: &Path, files: Vec<ConfigContentFile>) -> Vec<ProcessableFile> {
    let schema = ConfigContent {
        recipients: ConfigContentRecipients {
            direct: HashMap::new(),
            groups: HashMap::new(),
            files: HashMap::new(),
        },
        policies: ConfigPolicies::default(),
        files,
    };
    let config = ConfigFile::new(&base.join(".ragers.yaml"), schema);

    get_processable_files(&config).expect("processable files should be obtained")
}

/// Create a [ConfigContentFile] for `src` and `out`, with the default recipient.
fn file_entry(src: &str, out: Option<&str>) -> ConfigContentFile {
    ConfigContentFile {
        src: src.to_string(),
        out: out.map(str::to_string),
        recipients: vec!["user".to_string()],
        armor: None,
    }
}

#[test]
/// Test [`get_closest_config_path`]: Ensure that the file from cwd is retrieved.
fn test_get_closest_config_path_from_working_dir() {
    let (config_dir, config_path) = temp_config(None);

    let obtained_config = get_closest_config_path(config_dir.path())
        .expect("cannot obtain closest config path")
        .expect("no config files found, but is to be expected");

    assert!(is_same_file(config_path, obtained_config).expect("cannot check if is same file"));
}

#[test]
/// Test [`get_closest_config_path`]: Ensure that the file is retrieved from upper folders.
fn test_get_closest_config_path_from_upper_folder() {
    let (config_dir, config_path) = temp_config(None);

    let working_dir = config_dir.path().join("working_dir/");
    std::fs::create_dir(&working_dir).expect("could not create working directory");

    let obtained_config = get_closest_config_path(&working_dir)
        .expect("cannot obtain closest config path")
        .expect("no config files found, but is to be expected");

    assert!(is_same_file(config_path, obtained_config).expect("cannot check if is same file"));
}

#[test]
/// Test [`get_closest_config_path`]: Ensure that function also obtains the `.yml` version of the
/// config.
fn test_get_closest_config_path_find_yml() {
    let (config_dir, config_path) = temp_config(None);

    std::fs::remove_file(&config_path).expect("could not delete config path");

    let file = config_dir.path().join(".ragers.yml");
    std::fs::File::create(&file).expect("could not create config file");

    let obtained_config = get_closest_config_path(config_dir.path())
        .expect("cannot obtain closest config path")
        .expect("no config files found, but is to be expected");

    assert!(is_same_file(file, obtained_config).expect("cannot check if is same file"));
}

#[test]
/// Test [`get_closest_config_path`]: Ensure that the function does not load a directory in the
/// case it is named like the file. Who knows, am I right?
fn test_get_closest_config_path_no_load_dir() {
    let (config_dir, config_path) = temp_config(None);

    std::fs::remove_file(&config_path).expect("could not delete config path");

    let incorrect_dir = config_dir.path().join(".ragers.yaml");
    std::fs::create_dir(&incorrect_dir).expect("could not create incorrect directory");

    assert!(
        get_closest_config_path(&incorrect_dir)
            .expect("cannot obtain closest config path")
            .is_none()
    );
}

#[test]
/// Test [`ConfigContent::from_str`]: Ensure it can load a str representation of a config schema.
fn test_configcontent_from_str_valid_yaml() {
    let schema = basic_schema(&User::default());
    let schema_str = serde_saphyr::to_string(&schema).expect("schema should be serializable");

    assert!(ConfigContent::from_str(&schema_str).is_ok())
}

#[test]
/// Test [`get_processable_files`]: Ensure a source that already has its encrypted output is listed
/// only once.
fn test_glob_source_with_existing_output_listed_once() {
    let base = tempfile::tempdir().expect("could not create tempdir");
    touch(base.path(), "secrets/app.tmp");
    touch(base.path(), "secrets/app.tmp.age");

    let files = processable_files(base.path(), vec![file_entry("secrets/*.tmp", None)]);

    assert_eq!(files.len(), 1);
    assert_eq!(files[0].src, base.path().join("secrets/app.tmp"));
}

#[test]
/// Test [`get_processable_files`]: Ensure an output suffix with several extension will maps back
/// to its source.
fn test_glob_output_with_multiple_extension() {
    let base = tempfile::tempdir().expect("could not create tempdir");
    touch(base.path(), "data/only.txt.tar.age");

    let files = processable_files(base.path(), vec![file_entry("data/*.txt", Some("tar.age"))]);

    assert_eq!(files.len(), 1);
    assert_eq!(files[0].src, base.path().join("data/only.txt"));
    assert_eq!(files[0].out, base.path().join("data/only.txt.tar.age"));
}

#[test]
/// Test [`get_processable_files`]: Ensure glob characters in the config's own folder do not
/// affect the files that are found.
fn test_base_path_with_glob_characters() {
    let base = tempfile::tempdir().expect("could not create tempdir");
    let project = base.path().join("[perso]");
    touch(&project, "single.tmp");

    let literal = processable_files(&project, vec![file_entry("single.tmp", Some("single.age"))]);
    assert_eq!(literal.len(), 1);
    assert!(literal[0].out.is_absolute());

    let glob = processable_files(&project, vec![file_entry("*.tmp", None)]);
    assert_eq!(glob.len(), 1);
    assert_eq!(glob[0].src, project.join("single.tmp"));
    assert!(glob[0].out.is_absolute());
}
