# Shortcut CLI workflows

[Home](../README.md) · [Configuration](configuration.md) · [Command reference](../AI-INSTRUCTIONS.md) · [Template language](../STL_SPEC.md)

These recipes use a login bug (story `482`), a passkey rollout (epic `73`), and an
objective (`12`). Substitute IDs, states, and handles from your workspace. Start
with [setup](../README.md#get-started) if this is your first project.

- [Take a story from search to commit](#take-a-story-from-search-to-commit)
- [Attach files and append notes](#attach-files-and-append-notes)
- [Report epic and objective health](#report-epic-and-objective-health)
- [Publish and link documents](#publish-and-link-documents)
- [Search and page through results](#search-and-page-through-results)
- [Choose an output format](#choose-an-output-format)
- [Reuse a release plan](#reuse-a-release-plan)

> [!TIP]
> Keep `--dry-run` on the write examples until you've reviewed the request.
> A preview can still make read requests to resolve names, states, or current values.
> Git checkout and commit run locally even with `--dry-run`.

## Take a story from search to commit

Find the bug, print a suggested branch name, and preview an estimate.

```sh
shortcut search stories "login" --format '{id}  {name}'
# 482  Fix the login redirect

shortcut story branch --id 482
# bug/sc-482-fix-the-login-redirect

shortcut story update --id 482 --estimate 2 --dry-run
```

The branch prefix comes from the story type. Use `--prefix hotfix` to change it.
When you're ready to work, create and switch to the branch.

```sh
shortcut story branch --id 482 --checkout
```

After editing and staging your changes with Git, commit them. The CLI reads
`sc-482` from the branch name and adds `[sc-482]` to the message.

```sh
shortcut story commit -m "Preserve the redirect after sign-in"
```

On a branch without a story number, pass `--id 482`. Forward options to
`git commit` after `--`, for example `-- --signoff`.

### Assign work without dropping other owners

```sh
shortcut story list --story-type bug --limit 10 --format '{id} {story_type} {name}'
shortcut workflow --list
shortcut story update --id 482 --add-owner @alex \
  --state "In Progress" --unless-state "Done,Ready to Deploy" --dry-run
```

`--add-owner` keeps the current owners. Use `--owner` to replace the entire list.
`--state` takes a name or ID. `--unless-state` skips the update if the story
already matches a listed state. Use `shortcut workflow --id 123` with a workflow ID from the list to inspect its states.

## Attach files and append notes

To attach screenshots and append Markdown links to the description, use `--embed`.
To get snippets to paste elsewhere, use `--markdown`. Each command below previews
a separate upload.

```sh
shortcut story file upload --story-id 482 --embed before.png after.png --dry-run
shortcut file upload --story-id 482 --markdown after.png --dry-run
```

Uploads are batched in groups of up to four files. `--embed` requires a story ID.
For longer notes, read a file or pipe text from another tool. A single dash reads stdin.

```sh
shortcut story update --id 482 --append-description-file notes.md --dry-run
printf '%s\n' "Verified in Safari" | shortcut story update --id 482 --append-description-file - --dry-run
```

`--append-description-file` adds a paragraph. Use `--description-file` only when
you want to replace the description.

## Report epic and objective health

**Size** is an effort estimate. Set it on `epic create` or `epic update`, or choose
it in `epic create -i`. The accepted values are `small`, `medium`, `large`, and `xlarge`.

```sh
shortcut epic create --name "Roll out Passkeys" --size medium --dry-run
shortcut epic list --format '{id}  {size}  {name}'
shortcut epic update --id 73 --size large --dry-run
```

**Health** records how the work is going. Choose exactly one numeric target,
`--epic-id` or `--objective-id`. Use `get` to see the current status and `history`
to read the newest records first.

```sh
shortcut health get --epic-id 73
shortcut health history --objective-id 12 --format '{created_at}  {status}  {text}'
shortcut health create --epic-id 73 --status "At Risk" --text "Waiting for review" --dry-run
```

Each `create` adds a history entry. The four statuses are `On Track`, `At Risk`,
`Off Track`, and `No Health`. To correct an existing entry, use its **health UUID**
and supply `--text`, `--status`, or both. Omitted fields stay unchanged.

```sh
health_uuid=$(shortcut health get --epic-id 73 --quiet) &&
  if [ -n "$health_uuid" ]; then
    shortcut health update --id "$health_uuid" --text "Review scheduled for Friday" --dry-run
  fi
```

An epic or objective can have a current status with no saved record. In that case
`id` is `null` in JSON and `--quiet` prints nothing. Use `create` for the first entry.

## Publish and link documents

Document commands default to **Markdown**. If an existing script sends HTML, add
`--content-format html` before upgrading. The CLI now specifies the format on
writes, so the server's previous HTML default no longer applies.

Preview a brief from a file, or supply a string with `--content`.

```sh
shortcut doc create --title "Passkeys release brief" --content-file brief.md --dry-run
```

Once you've reviewed the request, the next command **creates the document** and
captures its UUID. The link is a separate operation, shown in preview mode.

```sh
doc_uuid=$(shortcut doc create --title "Passkeys release brief" --content-file brief.md --quiet) &&
  shortcut doc link --doc-id "$doc_uuid" --epic-id 73 --dry-run
```

Remove `--dry-run` from the `doc link` command alone to attach this document.
Run `shortcut epic docs --id 73` to verify. Reuse the UUID to export the body
or preview a title change that leaves the body intact.

```sh
shortcut doc get --id "$doc_uuid" --format '{content_markdown}'
shortcut doc update --id "$doc_uuid" --title "Passkeys launch plan" --dry-run
```

For HTML, select the format on both operations. `--content-format` controls
what Shortcut reads or returns. `--format` selects what the CLI prints.

```sh
shortcut doc update --id "$doc_uuid" --content-file brief.html --content-format html --dry-run
shortcut doc get --id "$doc_uuid" --content-format html --format '{content_html}'
```

In a template, the document's `name` becomes its title. Set `content_format: html`
in the document fields if `content` contains HTML.

## Search and page through results

```sh
shortcut search all "login" --format '{id}  {name}'
shortcut search documents "release brief" --format '{id}  {title}'
shortcut search stories "login" --page-size 50 --desc
```

`search all` requests stories, epics, iterations, and objectives. Its JSON
groups results under `stories`, `epics`, `iterations`, and `milestones` (objectives).
Use `search documents` for a title search. For a single stream of results, choose
a specific entity such as `search stories`.

The default page size is 25. Choose 1–250 results per page. Reuse the same query,
page size, and detail settings with each `--next`. The CLI accepts a raw cursor or
the API's `next` path or URL. It extracts the cursor and sends it to Shortcut,
without visiting the supplied URL.

This shell example uses `jq` to print the first page and, if present, the next one.

```sh
page=$(shortcut search stories "login" --page-size 50 --json) &&
  printf '%s\n' "$page" | jq -r '.data[] | [.id, .name] | @tsv'
next=$(printf '%s\n' "$page" | jq -r '.next // empty')
if [ -n "$next" ]; then
  shortcut search stories "login" --page-size 50 --next "$next" --json |
    jq -r '.data[] | [.id, .name] | @tsv'
fi
```

## Choose an output format

| Use case | Example |
| --- | --- |
| Inspect structured data | `shortcut story get --id 482 --json` |
| Pass compact data to an agent | `shortcut story list --toon` |
| Capture matching IDs | `shortcut search stories "login" --quiet` |
| Select columns | `shortcut epic list --format '{id} {name} {stats.num_stories_total}'` |
| Suppress color | `shortcut story list --no-color` |

When flags overlap, the CLI chooses `--json`, `--toon`, `--quiet` (`-q`), then
`--format`, in that order. The default is human-readable output. Supported fields
vary by command. Use `--json` to inspect a result before writing a script.

- `story get`, `create`, `update`, and `list` include the story data in JSON and
  TOON. `labels` contains names and `label_details` contains the label objects.
  Pull requests have a derived `status` of `merged`, `closed`, `draft`, or `open`.
  Custom fields include the resolved `field_name` alongside the IDs and value.
- `epic get`, `create`, and `update` return full epic records in JSON and TOON.
  `epic list` returns the smaller list records. Use `--desc` for descriptions.
- A request preview describes the proposed call. Parse the result of the real
  command if you need server-assigned IDs or timestamps.

## Reuse a release plan

The [release brief template](../examples/release-brief.shortcut.yml) names the
epic operation `rollout`. Its document uses `sc-$ref(rollout)` to include the
returned epic number in the text. Use [`doc link`](#publish-and-link-documents)
to also attach the document to the epic.

From the repository root, try both previews with the same input.

```sh
plan=examples/release-brief.shortcut.yml
shortcut template validate "$plan"
shortcut template run "$plan" --var release=Passkeys --dry-run
shortcut template sync "$plan" --var release=Passkeys --dry-run
```

**Choose one approach before applying.**

| Goal | Command | What happens on the next application |
| --- | --- | --- |
| Start a new rollout each time | `template run` | Each `create` runs again. |
| Revise the same rollout | `template sync` | Saved IDs let the CLI update earlier resources. |

Start with `sync` if you plan to keep editing. It cannot discover records created
by `run`. The first real sync writes `<template>.state.json` beside the template.
Keep that file for future syncs and use separate `--state` paths for different
workspaces. A preview uses placeholders for new resources and leaves saved state
untouched.

Real runs in human-readable mode prompt for confirmation. `--confirm` skips the
prompt, as do JSON and TOON output modes. Review a dry run before automating.
`--prune` deletes tracked resources removed from the template. Review its plan
with `--dry-run` first. See [the sync specification](../STL_SPEC.md#declarative-sync)
for aliases, repeat keys, and state handling.
