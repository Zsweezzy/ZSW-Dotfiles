# AGENTS.md — ZSW-Dotfiles

Chezmoi source state for one CachyOS desktop. Read this before touching files.

## Layout

- `.chezmoiroot` contains `home`; the chezmoi source state is `home/`
  (`dot_config/...`, `dot_local/...`, `dot_gtkrc-2.0`, `dot_spicetify/...`).
- `home/.chezmoiignore` lists theme-generated and runtime paths that chezmoi
  must not manage.
- `home/run_onchange_after_zsw-build-apps.sh.tmpl` builds `apps/*` and installs
  the binaries into the Quickshell `scripts/` dirs on apply.
- `apps/` holds Rust helpers (`notify-icons`); `docs/` holds the migration
  record. Both stay outside `home/`.
- `apply.sh` is a thin `chezmoi --source <repo> apply` compatibility shim.

## Sync direction

- Edit live files, then `chezmoi re-add <path>` to update `home/`, review with
  `chezmoi status` / `chezmoi diff`, and commit/push.
- `chezmoi apply` (or `./apply.sh`) restores `$HOME` from this repo.
- Do not put theme-generated output in `home/`: `~/.local/bin/theme` writes it
  (see `.chezmoiignore`). After a theme switch, `chezmoi re-add` the two hybrid
  spicetify files if their palette lines changed.
- Files containing the old hard-coded home path are templates
  (`*.tmpl` with `{{ .chezmoi.homeDir }}`).

## Ownership

Do not duplicate these here; they live in their own repos or systems:

| Path | Owner |
|---|---|
| `~/.config/themes`, `~/.local/bin/theme`, `~/.local/lib/theme` | `ZSW-CachyOSRebuild` |
| `~/.config/hypr` | `ZSW-CachyOSRebuild/home` |
| `~/.config/quickshell` | this repo (`home/dot_config/quickshell/ZSW-Quickshell`) |
| `~/.config/opencode` | `Zsweezzy/ZSW-OpencodeBackup` |
| `/etc`, root tweaks, GameMode, sysctls | `Zsweezzy/ZSW-CachyOSRebuild` |

## Rules

- Config files keep their comments exactly as the app expects them. A `#` line
  is often a documented key — never strip it. Zero-comment files stay
  zero-comment.
- Never commit generated Spicetify binaries/tokens/states; `.gitignore` covers
  them.
- Nothing sensitive belongs here.
- Run `bash -n apply.sh` after editing scripts. Validate the source state with
  `chezmoi --source . --destination "$(mktemp -d)" apply -v` before pushing.

## Verify

```bash
bash -n apply.sh
git status --short
chezmoi --source . status
```
