# Kovax TypeScript SDK

TypeScript client for the Kovax MCP browser runtime (Servo, single-agent).

## Install

```bash
npm install kovax-sdk
```

Or from source:

```bash
cd sdk/typescript
npm install
npm run build
```

## Usage

```typescript
import { KovaxClient } from "kovax-sdk";

const kovax = new KovaxClient({ backend: "servo" });
await kovax.start();

const result = await kovax.goto("https://example.com");
console.log(`Navigated to ${result.title}`);

const snapshot = await kovax.snapshot();
console.log(snapshot);

await kovax.fill("e3", "hello world");
await kovax.click("e5");

const md = await kovax.markdown();
console.log(md);

const png = await kovax.screenshot();

await kovax.stop();
```

## API

### Constructor

```typescript
new KovaxClient(options?: {
  binaryPath?: string;  // Path to kovax-mcp binary (default: "kovax-mcp")
  backend?: "servo";  // Only Servo is supported
  env?: Record<string, string>;  // Additional env vars
})
```

### Methods

- `start()` — Start the kovax-mcp process
- `stop()` — Stop the process
- `goto(url)` — Navigate to URL
- `snapshot(params?)` — Get accessibility tree
- `markdown()` — Get page as markdown
- `click(refId)` — Click element by ref
- `fill(refId, text)` — Fill textbox by ref
- `tabs()` — List tabs
- `tabFocus(tabId)` — Focus a tab
- `screenshot()` — Capture PNG screenshot
- `status()` — Get server status

There are no multi-session methods (`sessionNew` / `sessionList` / `sessionClose`).

## Requirements

- Node.js 18+
- `kovax-mcp` binary in PATH (or specify `binaryPath`) — Linux quality gate; Windows/macOS from CI Artifacts
- Optional `env`: `{ KOVAX_SHOW_WINDOW: "1" }`, `KOVAX_CONFIG` for local-dev policy
