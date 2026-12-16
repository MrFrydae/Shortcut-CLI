# Configuration and authentication

[Home](../README.md) · [Workflows](workflows.md) · [Development](development.md)

## Connect a project

Run these commands from your project root. Get a token from
[Shortcut's API token settings](https://app.shortcut.com/settings/account/api-tokens).

```sh
shortcut init
shortcut login
shortcut config-dir
shortcut story list --limit 5
```

`init` registers the current directory. `login` validates the token with Shortcut
and saves it for the selected project. If no project is registered, `login` can
initialize one. On an already registered project, go straight to `login` to
replace a token.

The interactive prompt hides what you type. If `SHORTCUT_API_TOKEN` is already
set to a nonblank value, `login` uses and saves that token instead of prompting.
An explicit `--token` takes priority, but command-line arguments can be visible
in process listings and shell history.

## Authenticate in CI

Provide `SHORTCUT_API_TOKEN` through the runner's secret store. A fresh checkout
still needs a registered project, even when credentials come from the environment.
On an ephemeral runner with a fresh home directory, use the following steps
after installing `shortcut`.

```sh
shortcut init
shortcut search stories "login" --page-size 25 --json
```

On a persistent runner, use `shortcut config-dir` to check for an existing
registration first. Regular API commands use a nonblank `SHORTCUT_API_TOKEN`
before checking the saved token. Skip `login` in CI to keep the token out of
the project's token file.

## Find the config directory and recover a saved token

```sh
shortcut config-dir
# /Users/you/.shortcut/projects/0123456789abcdef

shortcut config-dir --format '{token_path}'
# /Users/you/.shortcut/projects/0123456789abcdef/token

shortcut config-dir --json
```

Plain output and `--quiet` print one absolute directory path. `--json` and
`--toon` return `config_dir`, `token_path`, and `cache_dir`. The same field names
work in `--format`. These lookups work even if a token is expired or missing.
They do not open the token file, contact Shortcut, or create a registration.

To check what is on disk without printing the token, run this in a private
shell inside the project.

```sh
config_dir=$(shortcut config-dir) && ls -la "$config_dir"
```

The `token` file contains the token in plain text with mode `0600` on Unix.
To recover it, open the reported `token_path` in a trusted local editor. Keep
it out of logs, screenshots, and source control. If the file is absent, use
`shortcut login` to save a token. An environment variable alone leaves no file.

```text
~/.shortcut/projects/0123456789abcdef/
├── token
└── cache/
    ├── epic_state_cache.json
    ├── member_cache.json
    └── workflow_state_cache.json
```

This is an example layout. The CLI builds caches as it resolves workspace
names and IDs. Each project has its own cache directory.

## Subdirectories and Git worktrees

The 16 hex digits come from a 64-bit FNV-1a hash of the canonical project
path. Symlinks resolve to the same location. Moving or renaming a directory
can change its hash.

Ordinary checkouts use the nearest registered directory at or above your
current location. In a linked Git worktree the lookup order is as follows.

1. Look from the current directory up to and including the worktree root.
2. Check the main checkout and its ancestors.
3. Check the directories above the linked worktree.

When no registration exists, `init` or `login` in a linked worktree registers
the main checkout. Run `shortcut config-dir` in both locations to check which
credentials they share before changing a token.

## Shell completions

Generate the completion script for your shell. These commands write to the
named files, so keep any local customizations separately.

### Bash

With `bash-completion` enabled, use its per-user completion directory.

```sh
mkdir -p ~/.local/share/bash-completion/completions
shortcut completions bash > ~/.local/share/bash-completion/completions/shortcut
```

### Zsh

```sh
mkdir -p ~/.zfunc
shortcut completions zsh > ~/.zfunc/_shortcut
```

Add `fpath=(~/.zfunc $fpath)` to `~/.zshrc` before the call to `compinit`.
If your setup doesn't already initialize completions, add the following lines
after updating `fpath`.

```zsh
autoload -Uz compinit
compinit
```

### Fish

```fish
mkdir -p ~/.config/fish/completions
shortcut completions fish > ~/.config/fish/completions/shortcut.fish
```

## Troubleshooting

| Symptom | What to check |
| --- | --- |
| `config-dir` exits with status 1 and empty stdout | Read stderr. If no registration was found, return to the original project or inspect `~/.shortcut/projects/`. Initializing a moved project creates a fresh registration. |
| Results come from the wrong workspace | Check `shortcut config-dir` and whether `SHORTCUT_API_TOKEN` is set. A nonblank environment token overrides the file. |
| Login succeeds but later calls fail | Check the selected project, token permissions, and environment override. Run `shortcut login` with the intended credentials. |
| A documented flag is missing | Compare `shortcut --version` and the command's `--help` with the [source build](development.md#build-locally). |
