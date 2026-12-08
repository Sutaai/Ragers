---
icon: lucide/file-stack
---

<!----8<-- "draft-feature.md"-->

The top-level `files` list tells Ragers which files to encrypt and which recipients may decrypt them. Each entry maps a source (`src`) to an encrypted output (`out`). The same mapping is used in reverse when decrypting.

Paths in `src` are resolved relative to the directory containing the configuration file. A source can be a single path or a glob pattern. When a glob is used, Ragers pairs each matching source with an output path by appending the configured output suffix. Existing files that match either side of the mapping can be selected for encryption or decryption.

## Defining files

Each entry in `files` must include `src` and `recipients`. `out` and `armor` are optional.

```yaml
recipients:
  admin: age1...

files:
  # One source path and one explicit output path
  - src: secrets/database.yml
    out: encrypted/database.yml.age
    recipients:
      - admin

  # A glob: each matching file is outputed with an appended extension
  - src: secrets/*.yml
    recipients:
      - admin
```

If `out` is omitted for a single source, Ragers appends `.age` to its filename. For example, `secrets/database.yml` becomes `secrets/database.yml.age`.

## Paths and globs

A literal `src` identifies one path. A glob `src` identifies multiple paths; for example:

```yaml
files:
  - src: secrets/**/*.yml
    out: age
    recipients:
      - team
```

Glob metacharacters such as `*`, `?`, and `[...]` can be used to match paths. In a glob entry, `out` is a suffix, not a separate output directory or a filename template. Ragers appends it to each matched path with a dot, so the example above maps `secrets/app.yml` to `secrets/app.yml.age`. If omitted, the suffix defaults to `age`.

Ragers also checks for files matching the corresponding output pattern, such as `secrets/**/*.yml.age`, so those encrypted files map back to their source paths during decryption. Keep the mapping unambiguous: two entries must not resolve to the same source or output path.

For a literal `src`, `out` is instead the complete output path and is used as written. A relative `out` path is relative to the process's current working directory; it is not resolved relative to the configuration file. For glob entries, output paths are formed from the matched source paths and the suffix, so they stay alongside their sources.

## Reference

### `files`

A list of file mappings.

### `files[].src` ~*Required*~

The unencrypted source path, or a glob pattern that selects multiple source paths. Relative source paths are resolved from the configuration file's directory.

```yaml
files:
  - src: my/file.txt
    ...
```

### `files[].out` ~*Optional*~

Indicate the output path or extension to use when encrypting a file. The behavior of this key differs depending of the type of path you've defined in `src`:

- If a literal path is defined in `src`, a literal path must be passed, in which the encrypted content is written in.
    - If omitted, `.age` is appended to the source path, and is written in the same directory.
- If a glob is defined in `src`, `out` becomes an extension that is appended to the file name. Do not include the leading dot.
    - If omitted, defaults to `age`.

#### Literal

```yaml
# Type: path
# Default: same path as defined in `src`, with ".age" appended

files:
  - src: my/file.txt
    out: encrypted/file.txt.age
    ...

    # The decrypted content is read at "my/file.txt", and its encrypted output will be at "encrypted/file.txt.age".
```

#### Glob

```yaml
# Type: str
# Default: age

files:
  - src: my/**/file.txt
    out: age
    ...

    # Any filename "file.txt" in subdirectories of folder "my/" will be encrypted.
    # They will be encrypted in the same directory they are located, with the ".age" extension appended at their end to signify they're encrypted.
```


### `files[].recipients` ~*Required*~

A list of recipient aliases allowed to decrypt the file. Aliases can refer to direct recipients, recipient files (`file:alias`), or groups (`group:alias`). See [Recipients](recipients.md).

```yml
# Type: array of str

recipients:
  sutaai: age1dpt3kcal95wr3xyc6rx6s389s4d2xl62qnf3zmuk3ucv0gd0kvtszyldla

files:
  - src: my/file.txt
    recipients:
      - sutaai
```

### `files[].armor` ~*Optional*~

Whether to write encrypted output in the armored format.

Default: `false` (binary output).

```yaml
files:
  - src: secrets/token.txt
    armor: true
    ...
```
