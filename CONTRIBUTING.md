# Contributing

## Add your plugin to the catalog

Make it with `cargo hexa new` (see Hexa's
[plugin guide](https://github.com/0xtbug/Hexa/blob/dev/docs/plugins.md)),
then open a pull request that either:

- adds its folder to `plugins/` and an entry with its `path` to
  [`catalog.toml`](catalog.toml); or
- adds an entry with your repository and a release tag, if you'd rather keep
  the code yourself. Those aren't in the signed index yet, so Hexa doesn't
  offer them for now.

A plugin in `plugins/` needs:

- an id on a domain you own, such as `com.example.weather`;
- only the permissions it uses, with a comment in `plugin.toml` on what each
  risky one is for;
- tests in `tests/` that run the built plugin;
- a `category` and an `icon` in `plugin.toml`, so people can find it;
- a `README.md` that says what it does, how to use it, and why it asks for
  each permission. The catalog shows it before installing, with the pictures
  in `screenshots/` (up to 6, `.png` or `.jpg`, shown in name order);
- a `CHANGELOG.md`, newest version first, with a `## 1.0.0 (2026-12-24)`
  heading for each version. The catalog shows it as **What's new**, and the
  checks fail when the current version isn't in it.

What you add to this repository is licensed under
[Apache-2.0](LICENSE), like the rest of it.

A new example goes in `examples/`: one topic, one file, with tests, and a
line in [`examples/README.md`](examples/README.md).

## Work on the plugins

| Command | What it does |
|---|---|
| `sh scripts/test.sh [folder…]` | Checks, builds and tests every plugin and example, or those given. Pull requests run this. |
| `sh scripts/pack.sh [folder…]` | Packs every plugin, or those given, and their catalog pages into `dist/`, for **Install from file**. |

On Windows, run them in Git Bash. Set `CARGO_TARGET_DIR` to one folder for
all of them to save disk space and time.

To build against a local checkout of Hexa, copy
[`.cargo/config.toml.example`](.cargo/config.toml.example) to
`.cargo/config.toml` and fix the paths.

## Release (maintainers)

Raise `version` in the plugin's `plugin.toml` and `Cargo.toml`, say what
changed in its `CHANGELOG.md`, and merge.
Then run the **Release** workflow from the Actions tab: it tests, packs and
publishes every version that isn't out yet, and signs each into the catalog
index. To publish only one, push a tag `<folder>-v<version>`, such as
`system-monitor-v1.0.0`.

The workflow needs the catalog's secret key in the `HEXA_CATALOG_KEY`
secret (`cargo hexa keygen` makes one; its public half is built into Hexa).
An older version never replaces a newer one in the index.
