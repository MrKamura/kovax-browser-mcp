# Contributing to Kovax

Thanks for helping. This guide is the shortest path from a checkout to a pull request.

Kovax is a local MCP browser: one Rust binary with Servo inside, one cookie jar per process. Most first contributions do not need a Servo build.

## Where changes land

Open pull requests against **`dev`**. That is the only branch contributors merge into.

`master` is the release branch. Only the maintainer moves it, and only by rebase from `dev`. Do not open a pull request into `master`. A pull request into `master` from any other branch fails the `from-dev` check.

## Pick a task

Start with an issue labeled [`good first issue`](https://github.com/MrKamura/kovax-browser-mcp/issues?q=is%3Aissue+is%3Aopen+label%3A%22good+first+issue%22). Those are scoped so you can finish them without learning the Servo embed.

If you want to work on something else, open an issue first and wait for a reply. That avoids two people solving the same gap, or a change that fights the current architecture (Servo only, single-agent, policy on by default).

## What you can do without building Servo

These paths do not need LLVM, Clang, or a local `kovax-mcp` binary:

- Documentation (`README.md`, `docs/`, SDK READMEs)
- Example client configs under `examples/`
- Python SDK wrappers in `sdk/python/`
- TypeScript SDK wrappers in `sdk/typescript/`

Install the published binary if you want to try a call for real: see the [README quick start](README.md#quick-start).

## Build from source

Linux x86_64 is the quality gate. Windows and macOS builds are documented in [`docs/build-from-source.md`](docs/build-from-source.md).

You need Rust stable, LLVM/Clang 20, and the system packages listed on that page.

```bash
cargo build
cargo test
python3 scripts/http_smoke.py --binary target/debug/kovax-mcp
```

On Windows, keep `libEGL.dll` and `libGLESv2.dll` next to `kovax-mcp.exe`.

## Checks before you open a PR

For Rust changes:

```bash
cargo fmt --check
cargo clippy -- -D warnings
cargo test
```

CI on `dev` runs the same fmt, clippy, test, and HTTP smoke jobs on Ubuntu 24.04.

For SDK or docs changes, say in the PR how you checked the result. A README edit does not need `cargo test`. A new SDK method should show the tool name and argument names matching `src/mcp/server.rs`.

## Pull request notes

- Target `dev`. Do not target `master`.
- Keep the change to one issue when you can.
- Describe what changed and how you verified it.
- Do not commit secrets, tokens, or local MCP configs with real paths you care about.
- Match the surrounding style. Docs in this repo are English.

## Architecture constraints

Please keep these unless an issue says otherwise:

- Servo is the only backend. Do not revive Chrome, CDP, Firefox, or a stub.
- One process is one cookie jar. There are no `session_new` / `session_list` / `session_close` tools.
- Policy defaults stay on: HTTPS only, private hosts blocked, `file://` blocked, `evaluate_js` off.
- Rendering is offscreen. A PNG comes from `screenshot`.

## License

By contributing, you agree that your work is licensed under the MIT license in [`LICENSE`](LICENSE).
