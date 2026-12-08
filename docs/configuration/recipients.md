---
icon: lucide/user-key
---

Recipients are the entities that may decrypt encrypted files. Ragers encrypts each file for the recipients assigned to it. You can define recipients directly in `.ragers.yaml`, load them from a separate age recipient file, or group direct recipients under a reusable name.

Each recipient definition has an alias, which is used in a file entry's `recipients` list. See [File entries](files.md#reference).

## Defining recipients

There are three recipient forms:

- **Direct recipients**: an alias mapped to an age public recipient string.
- **Recipient files**: an alias mapped to a path containing public recipient strings.
- **Groups**: an alias mapped to a list of direct recipient aliases.

```yaml
recipients:
  sutaai: age1...
  github-runner: age1...

  files:
    contributors: keys/recipients.txt

  groups:
    maintainers:
      - sutaai
      - github-runner

files:
  - src: secrets.txt
    recipients:
      - sutaai
      - file:contributors
      - group:maintainers
```

In this example, the file is encrypted for the direct recipient `sutaai`, every recipient in `keys/recipients.txt`, and both members of the `maintainers` group. Recipient-file paths are resolved relative to the directory containing `.ragers.yaml`.

## Aliases

Use these forms to refer to recipients in `files[].recipients` and, for direct recipients, in groups:

| Recipient definition | Alias form                                             | Example             |
| -------------------- | ------------------------------------------------------ | ------------------- |
| Direct recipient     | The key under `recipients`                             | `sutaai`            |
| Recipient file       | `file:` followed by its key under `recipients.files`   | `file:contributors` |
| Group                | `group:` followed by its key under `recipients.groups` | `group:maintainers` |

The prefixes `file:` and `group:` are special. A direct recipient key beginning with either prefix is interpreted as a recipient-file or group alias instead. The keys `files` and `groups` are reserved for those definitions and cannot be used as direct recipient aliases.

## Reference

### `recipients`

A mapping of direct recipient aliases to age public recipient strings. Ragers currently supports standard age X25519 and SSH recipients.

!!! question

    Post-quantum keys are currently not available due to the current Rust implementation of `age` which does not support it yet. Support is planned as soon as made available.

```yaml
recipients:
  sutaai: age1...
  github-runner: ssh-ed25519 AAAA...
```

Use the key as the alias in a file entry:

```yaml
files:
  - src: secrets.txt
    recipients:
      - sutaai
```

### `recipients.files`

A mapping of aliases to recipient-file paths. Paths are resolved relative to the configuration file's directory. Each file contains one public recipient per line; blank lines and lines beginning with `#` are ignored.

```yaml
recipients:
  files:
    contributors: keys/recipients.txt

files:
  - src: secrets.txt
    recipients:
      - file:contributors
```

### `recipients.groups`

A mapping of group aliases to lists of **direct recipient aliases**. Groups let you assign the same set of direct recipients to multiple file entries. A group cannot contain `file:` or `group:` aliases.

```yaml
recipients:
  sutaai: age1...
  github-runner: age1...

  groups:
    maintainers:
      - sutaai
      - github-runner

files:
  - src: secrets.txt
    recipients:
      - group:maintainers
```
