---
description: Policies defines default behaviors of Ragers during encryption/decryption. This page lists possible options you can use to configure those behaviours to your liking.
icon: lucide/scroll-text
---

Policies defines the default behavior to use when working on a file. They are optional, as Ragers already provides default for their values.

Policies are defined at the top-level of your config file:

```yaml
policies:
  # Policies...
```

## Reference

### `armor`

Define if files shall be encrypted by default using an armored-file format, or be encrypted in binary format.
Setting this policy to `true` will make all files be encrypted in armored format.

```yaml
# Type: boolean
# Default: not set (Would default to "false" bsaed if file has armor defind)

policies:
  armor: true
```

!!! info

    This can be overriden per-file using the corresponding `armor` setting.
