# morocco-traffic

A Claude plugin for Moroccan traffic tickets (مدونة السير, Law 52.05 and Decree 2.10.420). See [the plugin README](plugins/morocco-traffic/README.md) for what it does.

## Install

**claude.ai or the Claude desktop app:** Customize > Plugins > Add > Add marketplace, then paste `https://github.com/dz07/morocco-traffic` and add **Morocco Traffic Law**. Skills need code execution turned on in settings.

**Claude Code:**

```sh
claude plugin marketplace add dz07/morocco-traffic
claude plugin install morocco-traffic@morocco-traffic
```

Update later with `claude plugin marketplace update morocco-traffic`.

## Layout

```
.claude-plugin/marketplace.json     the marketplace (this repo)
plugins/morocco-traffic/            the plugin
  skills/traffic/SKILL.md           instructions for Claude
  skills/traffic/references/        law map, decree notes, payment, worked examples
  skills/traffic/assets/            extracted text of both legal texts
  skills/traffic/scripts/traffic    launcher that picks the binary below
  skills/traffic/scripts/dist/      prebuilt binaries (Linux x64/arm64, macOS x64/arm64, Windows x64)
traffic-cli/                        Rust source of the traffic tool
```

## Develop

```sh
cargo test --release --manifest-path traffic-cli/Cargo.toml
cargo run --release --manifest-path traffic-cli/Cargo.toml -- article 186
```

The texts are compiled into the binary, so after changing `traffic-cli/` or `assets/`, rebuild the binaries. Pushing to `main` does it: the `build` workflow runs the tests, cross-compiles the five binaries with cargo-zigbuild and commits them. To build locally: `pip install ziglang cargo-zigbuild`, add the five rustup targets listed in `traffic-cli/build-dist.sh`, then run it.

Raise `version` in `plugins/morocco-traffic/.claude-plugin/plugin.json` on each release.

## Contributing

Corrections are welcome when they cite a source: the article, the page, and a link to the official text. Do not add names, plate numbers, ticket numbers or anything else that identifies a person.

## Licence

Code and notes: MIT. The legal texts are official publications of the Kingdom of Morocco, reproduced for reference; only the versions published in the Bulletin Officiel are binding. This is legal information, not legal advice.
