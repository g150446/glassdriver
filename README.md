# glassdriver

An auditable, safety-first runtime for AI agents that drive a browser.

> **Status: early scaffold.** Nothing usable yet.

## Why

Agent browsers are getting fast and capable, but the strongest ones ship a closed
browser binary. Teams that must audit what touches their data (healthcare,
government, finance, internal tools) need every layer to be inspectable.

glassdriver is fully open source end to end:

- **Browser:** Chromium (Chrome for Testing), driven by
  [agent-browser](https://github.com/vercel-labs/agent-browser) (Apache-2.0).
- **Runtime:** this repository (Apache-2.0), written in Rust. No resident Node.js.

## Ideas

- **One script, many steps.** An agent writes a multi-step task as a single script
  instead of a slow "call a command, look, call again" loop. Scripts run in an
  embedded, capability-limited JS engine: they can call browser actions, nothing else
  (no file system, no network).
- **Site learnings.** Per-site notes (page structure, stable selectors, what to wait
  for, pitfalls) live in files and get better with use.
- **Safety built in, not bolted on.**
  - Domain allowlist, enforced by agent-browser and checked again here.
  - Writes need an `Approver`. Without one, the runtime is read-only.
  - After a write, read the value back and compare it with what was approved.
  - Stale element references are never guessed; take a fresh snapshot instead.
  - Every action can be sent to an audit hook supplied by the host application.
- **Handoff.** When a login challenge or an unexpected screen appears, show the
  browser to a human, then resume.

## Layout

```
crates/glassdriver       library
crates/glassdriver-cli   command-line tool (`glassdriver`)
sites/                   site learnings (public sites and dummy pages only)
scripts/check-public.sh  pre-publish content check
```

## Contributing rules

Examples, tests, fixtures and site learnings may use **public sites or self-made
dummy pages only**. Never commit real personal data, credentials, or notes about
private systems. `scripts/check-public.sh` runs in CI and should run before every push.

## License

Apache-2.0. See [LICENSE](LICENSE) and [NOTICE](NOTICE).
