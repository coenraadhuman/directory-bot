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
  ghcr.io/coenraadhuman/directory-bot:latest
```

## Configuration

Settings are read from the environment, where `source.directory` becomes `DIRECTORY_BOT_SOURCE_DIRECTORY`, and from an
optional `directory-bot.properties` mounted in `/config`. The file wins when both are present. The bot refuses to start
when the file exists but cannot be read, or when a `true`/`false` setting has any other value. Unknown properties in the
file are ignored with a warning.

| Property | Default | Description |
|---|---|---|
| `configuration.directory` | `/config` | Directory of the optional properties file (environment only) |
| `source.directory` | required | Directory that holds the real files |
| `target.directory` | required | Directory that receives the symlinks |
| `single.execution` | `false` | Sync once and exit, instead of continuously |
| `symlink.creation.avoid.valid.overwrite` | `true` | On a name clash, add a checksum to the new symlink instead of replacing the existing one |
| `skip.file.extensions` | none | Comma separated, without spaces: `.txt,.nfo` |

Set `RUST_LOG=warn` for quieter logs, `RUST_LOG=debug` to see every file that is checked or skipped, and `TZ` for local
timestamps.

With `single.execution` the exit code is 1 when the sync was skipped or any file failed: the reason is on stderr, failed
files are in the log.
Otherwise errors are only logged, and the next sync tries again.

## Safeguards

- When the source directory is empty while the target directory has symlinks into it, the sync is skipped: the source is
  probably not mounted. If you emptied it on purpose, remove those symlinks yourself.
- Moves between file systems are copied to a hidden `.directory-bot-partial-*` file first, which only gets its real name
  once complete. After a killed run the next sync starts that copy again.

## Development

Needs Rust and a linker (`build-essential` on Debian and Ubuntu).

```bash
cargo test
docker build -f src/docker/Dockerfile -t directory-bot .
```

### Releases

Every push to `main` is checked and then released by [semantic-release](https://semantic-release.gitbook.io), based on
the [Conventional Commits](https://www.conventionalcommits.org) since the last tag: `feat:` and breaking changes (`!`)
make a minor release, `fix:` and `perf:` a patch, and other types none. A release updates `CHANGELOG.md` and the version,
tags the commit, attaches the binaries to a GitHub release and publishes the Docker image, including `latest`.
