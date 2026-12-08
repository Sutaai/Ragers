---
icon: lucide/shield-cog-corner
---

Git hooks can run checks during a Git workflow. Ragers provides `ragers-check-decrypted-files`, which checks whether paths being processed by the hook match configured plaintext source files that still exist in the working tree.

!!! danger

    Hooks are not to be trusted entirely and is only a supplementary safeguard against secret leakage. Review **EVERY** commit you will create to ensure they do not contain files that are supposed to be encrypted.

This guide uses [prek](https://prek.j178.dev/), which is used in Ragers development. You can also use [pre-commit](https://pre-commit.com/).

## Set up the hook with prek

Install [prek](https://prek.j178.dev/installation/), then initialize the Git hook from your repository root:

```sh
prek init
```

Add Ragers repository to `prek.toml` and select the `ragers-check-decrypted-files` hook. Set `rev` to `HEAD` to use the repository's current default-branch revision:

```toml
[[repos]]
repo = "https://codeberg.org/Sutaai/Ragers"
rev = "HEAD"
hooks = [
  { id = "ragers-check-decrypted-files" }
]
```

!!! tip

    Using a commit revision is much more preferable to lock the version you use. Make sure to keep stuff up to date! (Use tools such as [Renovate](<https://docs.renovatebot.com/>) for that matter)

If you use pre-commit instead, add the equivalent to `.pre-commit-config.yaml`:

```yaml
repos:
  - repo: https://codeberg.org/Sutaai/Ragers
    rev: HEAD
    hooks:
      - id: ragers-check-decrypted-files
```

## Run the check

Run the hook against all repository files with:

```sh
prek run ragers-check-decrypted-files --all-files
```

When the hook runner passes files to the checker, Ragers compares those paths with the configured `src` paths. If a matching plaintext source still exists, the hook prints `DECRYPTED FILE FOUND` and exits with a failure status. See [File configuration](/configuration/files) for how to declare source paths and encrypted outputs.

## Arguments

The hook executable accepts optional arguments to configure its behavior:

### `-c/--config`

Use the specified Ragers configuration file.
A relative path is resolved from the process's current working directory.

If omitted, search from `--working-dir` (or the current working directory) upward for `.ragers.yaml` or `.ragers.yml`.

### `--working-dir`

Existing directory to use as the working directory for configuration discovery and source-file checks.
Defaults to the process's current working directory. To be deprecated.
