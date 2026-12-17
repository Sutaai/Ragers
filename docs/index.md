# Ragers

![](./assets/banner-light.png){ .dark-only }
![](./assets/banner-dark.png){ .light-only }

**Encrypt files in your repository and share them with the right people.** Ragers is a command-line tool for managing age-encrypted files: configure their source and their recipients once, and easily decrypt/encrypt them in your working directory.

[Build from source](/installation){ .md-button .md-button--primary }
[Configure Ragers](/configuration){ .md-button }

Ragers is free open-source software, licensed under the [AGPLv3](https://www.gnu.org/licenses/agpl-3.0.html).

!!! warning

    Ragers is currently a pre-1.0 software. Expect breaking changes before a stable release. No changelog is kept until then.

![A GIF representing how Ragers work](<./assets/demo.gif>)

# Features

<div class="grid cards" markdown>

- :lucide-code: __Open-source__

    ---

    Ragers is open-source software, you can contribute, propose suggestions, and review the code.

- :lucide-shield-ban: __Based on `age`__

    ---

    Using `age` for encrypting your files, you are using the latest cryptographics solutions currently used.

- :lucide-git-graph: __Git-friendly__

    ---

    An optional [git hook](/git-hook) can be installed on your clone to prevent you from ever committing unencrypted files.

- :lucide-zap: __Made with Rust, baby!__

    ---

    Written in Rust, your files are processed as quickly as humanly possible!

</div>
