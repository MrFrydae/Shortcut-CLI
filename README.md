<h1 align="center">Shortcut CLI</h1>

<p align="center">
  Find a story, start a Git branch, and share a release update from your terminal.
</p>

<p align="center">
  <a href="https://github.com/MrFrydae/Shortcut-CLI/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/MrFrydae/Shortcut-CLI/actions/workflows/ci.yml/badge.svg"></a>
  <a href="https://github.com/MrFrydae/Shortcut-CLI/releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/MrFrydae/Shortcut-CLI?color=7357d6"></a>
  <a href="https://github.com/MrFrydae/homebrew-tap"><img alt="Homebrew tap" src="https://img.shields.io/badge/Homebrew-MrFrydae%2Ftap-e69935"></a>
  <a href="LICENSE"><img alt="License AGPL-3.0" src="https://img.shields.io/badge/License-AGPL--3.0-087c76"></a>
</p>

<p align="center">
  <a href="#get-started">Get started</a> ·
  <a href="docs/workflows.md">Workflows</a> ·
  <a href="#command-guide">Commands</a> ·
  <a href="STL_SPEC.md">Templates</a> ·
  <a href="docs/development.md">Contributing</a>
</p>

<p align="center">
  <a href="docs/workflows.md#take-a-story-from-search-to-commit"><img src="docs/terminal.svg" width="840" alt="Search for login, print the branch bug/sc-482-fix-the-login-redirect, and preview a two-point estimate for story 482. Follow the link for copyable commands."></a>
</p>

`shortcut` is a Rust CLI for the [Shortcut REST API v3](https://developer.shortcut.com/api/rest/v3).
Use interactive prompts to create stories and epics, pipe search results into a script, or
describe a repeatable rollout in YAML. Each project can use its own Shortcut workspace.

## Get started

Install with Homebrew on macOS or Linux.

```sh
brew tap MrFrydae/tap
brew install shortcut
```

You can also [download a binary](https://github.com/MrFrydae/Shortcut-CLI/releases/latest)
for ARM64 or x86-64. This guide follows the source tree. To try changes ahead of the
latest release, run `cargo install --locked --path .` from a [local checkout](docs/development.md).

From your project directory, run the commands below. Paste a
[Shortcut API token](https://app.shortcut.com/settings/account/api-tokens)
at the hidden login prompt.

```sh
shortcut init
shortcut login
shortcut story list --limit 5
```

Try `shortcut story create -i` for a guided walkthrough, or
[configure a CI job](docs/configuration.md#authenticate-in-ci) with `SHORTCUT_API_TOKEN`.

## Preview a release update

Suppose the rollout has grown and the team is waiting for a review. Estimate the
effort on the epic and preview the note that explains the risk.

```sh
shortcut epic update --id 73 --size large --dry-run
shortcut health create --epic-id 73 --status "At Risk" \
  --text "Waiting for review" --dry-run
```

The second command shows exactly what would be sent.

```text
[dry-run] POST /api/v3/epics/73/health
{
  "status": "At Risk",
  "text": "Waiting for review"
}
```

Use your own epic ID and remove `--dry-run` to publish. Each new health record
adds to the history. To correct an earlier note, [edit it by UUID](docs/workflows.md#report-epic-and-objective-health).

## Turn a checklist into a template

The [release brief](examples/release-brief.shortcut.yml) creates a medium-sized epic,
then puts its returned ID in a Markdown document with rollout and rollback questions.
From this repository, validate and preview both requests without creating anything.

```sh
shortcut template validate examples/release-brief.shortcut.yml
shortcut template run examples/release-brief.shortcut.yml --var release=Passkeys --dry-run
```

Use `template run` for a fresh set of resources each time. For a plan you'll revise,
[start with `template sync`](docs/workflows.md#reuse-a-release-plan) so future edits
target the same records.

## Command guide

| I want to… | Start here |
| --- | --- |
| Find work across the workspace | [`search all`, `search stories`, `search documents`](docs/workflows.md#search-and-page-through-results) |
| Work on a story, task, comment, or link | [`story`, `story branch`, `story commit`](docs/workflows.md#take-a-story-from-search-to-commit) |
| Attach a screenshot or import notes | [`file`, `story file`, `story update`](docs/workflows.md#attach-files-and-append-notes) |
| Plan a release and track risk | [`epic`, `objective`, `health`](docs/workflows.md#report-epic-and-objective-health), `iteration` |
| Write a brief and link it to an epic | [`doc`, `epic docs`](docs/workflows.md#publish-and-link-documents) |
| Discover people, teams, and states | `member`, `group`, `workflow` |
| Organize and classify work | `project`, `category`, `label`, `custom-field` |
| Automate a report | [`--json`, `--toon`, `--quiet`, `--format`](docs/workflows.md#choose-an-output-format) |
| Find the current project's credentials and cache | [`init`, `login`, `config-dir`](docs/configuration.md) |

Run `shortcut --help` to explore, or `shortcut story update --help` for a specific command.

> [!IMPORTANT]
> **Sending HTML?** Document commands now default to Markdown. Add `--content-format html`
> to HTML reads and writes, or set `content_format: html` in a template.
> See the [document examples](docs/workflows.md#publish-and-link-documents).

## Documentation

- [Workflow recipes](docs/workflows.md) cover Git, pagination, reporting, documents, and templates.
- [Configuration](docs/configuration.md) covers tokens, Git worktrees, shell completions, and recovery.
- [Command reference for agents](AI-INSTRUCTIONS.md) lists flags, identifiers, and output conventions.
- [Shortcut Template Language](STL_SPEC.md) includes a [JSON Schema](stl-schema.json) and [runnable examples](examples/).
- [Development guide](docs/development.md) explains the build, tests, API client, and releases.

Licensed under the [GNU Affero General Public License v3.0](LICENSE).
