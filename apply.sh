#!/usr/bin/env bash
# apply.sh — compatibility wrapper while bootstrap.sh moves to `chezmoi apply`.
# Theme folders are retired; all dotfiles are managed from `home/` by chezmoi.
set -euo pipefail

REPO="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
exec chezmoi --source "$REPO" apply
