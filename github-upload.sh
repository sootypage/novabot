#!/usr/bin/env bash
set -euo pipefail
cd -- "$(dirname -- "${BASH_SOURCE[0]}")"
trap 'echo "Upload failed. Resolve the error above and run the script again." >&2' ERR

if ! command -v git >/dev/null 2>&1; then
    echo "Install Git first (Ubuntu: sudo apt install git)." >&2
    exit 1
fi
if [[ ! -e .git ]]; then git init -b main; fi
if [[ -n "$(git rev-parse --show-prefix)" ]]; then
    echo "Run this script from its own NovaBot Git repository." >&2
    exit 1
fi

origin=''
if git remote | grep -qx origin; then origin=$(git remote get-url origin); fi
repository_url=${1:-${origin:-https://github.com/sootypage/novabot}}
if [[ ! "$repository_url" =~ ^(https://github\.com/|git@github\.com:)[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+/?$ ]]; then
    echo "Use a GitHub HTTPS or SSH repository URL, without a token in the URL." >&2
    exit 1
fi
if [[ -n "$origin" && "$origin" != "$repository_url" ]]; then
    echo "The origin remote points somewhere else. Check git remote -v before uploading." >&2
    exit 1
fi
if [[ -z "$(git config --get user.name || true)" || -z "$(git config --get user.email || true)" ]]; then
    echo 'Set your Git identity first: git config --global user.name "Your Name" and git config --global user.email "you@example.com"' >&2
    exit 1
fi
branch=$(git branch --show-current)
if [[ -z "$branch" ]]; then
    echo "Check out a branch before uploading (the repository has a detached HEAD)." >&2
    exit 1
fi
if [[ -n "$(git ls-files -ci --exclude-standard)" ]]; then
    echo "Some ignored files are already tracked. Run git ls-files -ci --exclude-standard and untrack those files before uploading." >&2
    exit 1
fi
# Preserve reference pictures stored inside Cargo's ignored build directory.
if [[ ! -e scam_images ]]; then
    for image_folder in target/debug/scam_images target/release/scam_images; do
        if [[ -d "$image_folder" ]]; then
            cp -R -- "$image_folder" scam_images
            echo "Copied reference pictures to scam_images so Git can upload them."
            break
        fi
    done
fi
if [[ -z "$origin" ]]; then git remote add origin "$repository_url"; fi
git add --all
if git diff --cached --quiet; then
    echo "No new changes to commit."
else
    result=$?
    if [[ "$result" -ne 1 ]]; then exit "$result"; fi
    git commit -m "${2:-Update NovaBot}"
fi
git push --set-upstream origin "$branch"
echo "NovaBot uploaded. Secrets, build output and runtime data are excluded by .gitignore."
