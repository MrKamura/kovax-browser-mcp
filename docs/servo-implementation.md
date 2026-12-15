# Servo backend

Kovax embeds Servo as the only production browser backend. One process owns one cookie jar (single-agent). Module: [`src/browser/servo.rs`](../src/browser/servo.rs).

## Shape

- Dedicated Servo event-loop thread + async MCP tools talking over channels.
- Default: `SoftwareRenderingContext` (offscreen). Set `KOVAX_SHOW_WINDOW=1` for a visible `winit` window + `WindowRenderingContext`.
- `ServoBuilder`, `WebViewBuilder`, `WebViewDelegate`.
- Paint on `notify_new_frame_ready` (software) or `RedrawRequested` + `present` (window); navigate via `load`; JS via `evaluate_javascript`.
- Closing the OS window hides it; the MCP process keeps running.
- Policy runs before navigate and again on the final URL after load.
- Redirects are checked post-load / via `NavigationRequest` when the URL is known before commit (no Fetch-style pre-request gate).
- No browser-context API — isolation is not promised.

## Observations and actions

| Capability | Notes |
|------------|--------|
| snapshot / markdown | Visible elements with stable `eN` refs |
| screenshot | PNG from software render |
| click / fill | By snapshot ref |
| tabs / tab_focus | Same process, same jar |
| evaluate_js | Only when `allow_evaluate_js` is on |
| cookies | get/set/clear via SiteDataManager and/or `document.cookie`; optional load/save of one profile at start |

## Platform

Supported build: **Linux x86_64**, Ubuntu 24.04 + LLVM 20 (see CI). Local Windows without a working LLVM/Servo toolchain is unsupported for this path.

## Spike

[`examples/servo_cookie_spike.rs`](../examples/servo_cookie_spike.rs) remains a regression for the shared-jar reality (`LEAKED` is expected without upstream isolation).
