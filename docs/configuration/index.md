# Configuration

Ragers reads a YAML configuration file to determine which files to process and which recipients can decrypt them. The default file name is `.ragers.yaml` (or `.ragers.yml`, if both exists, `.yaml` wins). The configuration file is also the base directory for source paths and recipient-file paths; see [Files](files.md) and [Recipients](recipients.md) for details.

A minimal configuration looks like this:

```yaml
recipients:
  team: age1...

files:
  - src: secrets.txt
    recipients:
      - team
```

`recipients` is required. `files` may be omitted if there are no file mappings. See [Recipients](recipients.md) to define recipients and [Files](files.md) to configure paths and per-file options.

## Selecting a configuration file

Use `--config` (or `-c`) to provide a configuration file explicitly. The `RAGERS_CONFIG` environment variable can be used instead. An explicitly provided path is used directly; automatic lookup is skipped.

If neither is set, Ragers searches from the current working directory upward through its parent directories to the filesystem root. It uses the first matching file it finds. If no configuration file is found, the command exits with an error.

When both default names exist in the same directory, `.ragers.yaml` takes precedence over `.ragers.yml`. A configuration file in a nearer directory takes precedence over files in its ancestors, regardless of extension.
