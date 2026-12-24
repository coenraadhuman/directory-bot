#!/bin/sh
# Writes the release version into Cargo.toml and Cargo.lock; run by semantic-release and the release build.
set -eu
version=${1:?usage: set-version.sh <version>}
cd "$(dirname "$0")/.."

sed -i "0,/^version = .*/s//version = \"$version\"/" Cargo.toml
sed -i "/^name = \"directory-bot\"\$/{n;s/^version = .*/version = \"$version\"/}" Cargo.lock

grep -qx "version = \"$version\"" Cargo.toml
grep -A1 -x 'name = "directory-bot"' Cargo.lock | grep -qx "version = \"$version\""
