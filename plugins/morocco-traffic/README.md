# Morocco Traffic Law

Ask Claude about a Moroccan traffic ticket (مخالفة، غرامة، محضر، amende, radar) and get a verdict you can check: the decree article for the driving rule, the law article for the fine, the PDF page of each, the fine class, the amount for the date you pay, licence points, the cost of contesting, and the official sites to pay and download the Treasury receipt.

## Install

In Claude Code:

```
/plugin install morocco-traffic --marketplace dz07/morocco-traffic
```

In claude.ai or the desktop app: Customize > Plugins > Add > Add marketplace, paste `https://github.com/dz07/morocco-traffic`, then add **Morocco Traffic Law**.

Also works, less tested, in OpenAI Codex and the ChatGPT desktop app (`codex plugin marketplace add dz07/morocco-traffic`, then `codex plugin add morocco-traffic@morocco-traffic`) and in Gemini CLI (`gemini skills install https://github.com/dz07/morocco-traffic.git --path plugins/morocco-traffic/skills/traffic`). See the [repository README](../../README.md#other-agents).

## Use it

Describe what happened, ideally with the ticket's wording and amount: "I was fined for not using my indicator on a roundabout, is that legal?" or "رادار، 2 نقط، شحال خاصني نخلص؟". In Claude Code the skill is also available as `/morocco-traffic:traffic`.

## What's inside

- The skill: how to answer, the fine table, points, deadlines and contesting rules, with page references.
- `traffic`: a small Rust tool with both legal texts built in. It finds articles and Arabic phrases despite the scrambled PDF extraction, and works out the fine for a payment date.
- The texts: Law 52.05 (consolidated 10 July 2024, Secrétariat Général du Gouvernement) and Decree 2.10.420 (Ministry of Justice portal).

## Data

The `traffic` tool runs locally from the plugin's own files and sends nothing anywhere. When the bundled texts do not hold an answer, the skill asks the agent to search the web for an official source; the search goes through the agent's own web tool. The plugin stores nothing.

## Limits

Legal information, not a lawyer's advice. Checked in November 2026. Only the texts published in the Bulletin Officiel are binding, and Decree 2.25.145 (2026, electric scooters) was not read.
