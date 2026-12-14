# morocco-traffic

A Claude plugin for Moroccan traffic tickets (مدونة السير, Law 52.05 and Decree 2.10.420). See [the plugin README](plugins/morocco-traffic/README.md) for what it does.

## Read the law

For anyone who wants the source itself, not a summary:

- **[Law 52.05, مدونة السير على الطرق (PDF, Arabic, 126 pages)](law-52-05-2024-07-10.pdf)**: consolidated version of 10 July 2024 published by the Secrétariat Général du Gouvernement. Page numbers quoted by the plugin are the PDF viewer's pages (printed footer + 1). Where to start: licence points p. 11 and p. 40–41, contraventions and fine classes p. 76–82, fixed fines and payment p. 93–96, contesting p. 97, immobilisation and impound p. 42–50, alcohol p. 89–90.
- **[Decree 2.10.420, the rules of the road](https://adala.justice.gov.ma/api/uploads/2024/11/25/%D9%85%D9%80%D8%B1%D8%B3%D9%80%D9%88%D9%85%20%D8%B1%D9%82%D9%80%D9%85%202.10.420%20%D8%A8%D8%AA%D8%B7%D8%A8%D9%8A%D9%82%20%D8%A3%D8%AD%D9%83%D8%A7%D9%85%20%D8%A7%D9%84%D9%82%D8%A7%D9%86%D9%88%D9%86%20%D8%B1%D9%82%D9%85%2052.05%20%D8%A7%D9%84%D9%85%D8%AA%D8%B9%D9%84%D9%82%20%D8%A8%D9%85%D8%AF%D9%88%D9%86%D8%A9%20%D8%A7%D9%84%D8%B3%D9%8A...%20%281%29-1732543397046.pdf)** (Ministry of Justice portal, Arabic, 50 pages): priority, roundabouts, signalling, speed limits, parking.
- **[Common offences, precomputed](plugins/morocco-traffic/skills/traffic/references/offences.md)**: about 50 offences with article, page, class, fine, points and impound, plus how points are counted and recovered.
- **[Worked cases](plugins/morocco-traffic/skills/traffic/references/cases.md)**: roundabout, motorcycle stunt, alcohol test, accident, points over time.

Only the texts published in the Bulletin Officiel are binding; the consolidated PDF says so on its cover.

## Install

**claude.ai or the Claude desktop app:** Customize > Plugins > Add > Add marketplace, then paste `https://github.com/dz07/morocco-traffic` and add **Morocco Traffic Law**. Skills need code execution turned on in settings.

**Claude Code:**

```sh
claude plugin marketplace add dz07/morocco-traffic
claude plugin install morocco-traffic@morocco-traffic
```

Update later with `claude plugin marketplace update morocco-traffic`.

### Other agents

Claude is the main target: the skill is written and tested for it. The same skill folder also loads in other agents that read the open Agent Skills format (`SKILL.md`). They get the same texts, tool and rules, but they are not tested as closely.

**OpenAI Codex CLI and the ChatGPT desktop app** (repo marketplace in `.agents/plugins/marketplace.json`):

```sh
codex plugin marketplace add dz07/morocco-traffic
```

```sh
codex plugin add morocco-traffic@morocco-traffic
```

Or run `codex`, type `/plugins` and install **Morocco Traffic Law**. In the ChatGPT desktop app, open the Plugins tab. Update with `codex plugin marketplace upgrade morocco-traffic`.

**Gemini CLI** (skill only, no extension needed; add `--consent` to skip the confirmation prompt):

```sh
gemini skills install https://github.com/dz07/morocco-traffic.git --path plugins/morocco-traffic/skills/traffic
```

## Layout

```
law-52-05-2024-07-10.pdf            the law itself, for reading
.claude-plugin/marketplace.json     the Claude marketplace (main)
.agents/plugins/marketplace.json    the Codex / ChatGPT marketplace
plugins/morocco-traffic/            the plugin
  .claude-plugin/plugin.json        Claude manifest (main)
  plugin.json                       portable manifest (Codex, ChatGPT)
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

Raise `version` on each release in both manifests: `plugins/morocco-traffic/.claude-plugin/plugin.json` and `plugins/morocco-traffic/plugin.json`. Keep the skill itself agent-neutral: anything Claude-specific in `SKILL.md` needs a fallback, as `${CLAUDE_SKILL_DIR}` already has.

## Contributing

Corrections are welcome when they cite a source: the article, the page, and a link to the official text. Do not add names, plate numbers, ticket numbers or anything else that identifies a person.

## Licence

Code and notes: MIT. The legal texts are official publications of the Kingdom of Morocco, reproduced for reference; only the versions published in the Bulletin Officiel are binding. This is legal information, not legal advice.
