# directory-bot

Dockerized application meant to provide the following functionality between a source directory and a target directory:

- Symlink all files (with an absolute path) from a source directory to a target directory.
- Move any non-symlinked files that exist on the target directory to the primary directory.
- Clean invalid symlinks in target directory.

## Docker

```bash
docker run \
  -e PUID="$(id -u)" -e PGID="$(id -g)" \
  -e DIRECTORY_BOT_SOURCE_DIRECTORY=/working-directory/source \
  -e DIRECTORY_BOT_TARGET_DIRECTORY=/working-directory/target \
  -v /your/machine/root/directory:/working-directory \
  -v /your/machine/config/directory/for/application:/config \
  ghcr.io/coenraadhuman/directory-bot:latest
```

Use the `filebot-latest` tag for renames via FileBot, with its licence in `/config/license.psm`.

## Configuration

Settings are read from `/config/directory-bot.properties`, or from the environment: `source.directory` becomes
`DIRECTORY_BOT_SOURCE_DIRECTORY`. The file wins when both are present.

| Property | Default | Description |
|---|---|---|
| `configuration.directory` | `/config` | Directory of the properties file, database and licence (environment only) |
| `source.directory` | required | Directory that holds the real files |
| `target.directory` | required | Directory that receives the symlinks |
| `single.execution` | `false` | Sync once and exit, instead of continuously |
| `symlink.creation.avoid.valid.overwrite` | `true` | On a name clash, add a checksum to the new symlink instead of replacing the existing one |
| `skip.file.extensions` | none | Comma separated, without spaces: `.txt,.nfo` |
| `filebot.rename.enable` | `false` | Name symlinks using FileBot |
| `filebot.rename.format` | `{ plex.id }` | FileBot format expression |
| `filebot.skip.rename.failed.files` | `true` | Create no symlink when FileBot finds no name |

Set `RUST_LOG=warn` for quieter logs, and `TZ` for local timestamps.

## Development

Needs Rust and a C compiler (`build-essential` on Debian and Ubuntu).

```bash
cargo test
docker build -f src/docker/Dockerfile -t directory-bot .
```

### Releases

Every push to `main` is checked and then released by [semantic-release](https://semantic-release.gitbook.io), based on
the [Conventional Commits](https://www.conventionalcommits.org) since the last tag: `feat:` and breaking changes (`!`)
make a minor release, `fix:` and `perf:` a patch, and other types none. A release updates `CHANGELOG.md` and the version,
tags the commit, attaches the binaries to a GitHub release and publishes the Docker images, including `latest`.
