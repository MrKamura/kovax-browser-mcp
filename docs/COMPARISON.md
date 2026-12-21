# Kovax MCP vs Competitors

Positioning of Kovax MCP against alternative solutions for browser automation with AI agents.

## Brief Comparison

| Criterion | **Kovax MCP** | Browser Use | Firecrawl | Playwright MCP |
|----------|---------------|-------------|-----------|----------------|
| **Type** | MCP server | Python library | Cloud API | MCP server |
| **Tokens** | ✅ 5-12x fewer | ❌ Screenshots | ⚠️ Depends | ❌ Screenshots |
| **Memory** | ✅ Lower (see note) | ❌ High | N/A (cloud) | ❌ High |
| **Security** | ✅ Policy defaults + opt-in | ❌ None | ⚠️ Basic | ❌ None |
| **Speed** | See note | ❌ Slower | ⚠️ Network | ❌ Slower |
| **Size** | ✅ Single binary (Servo embed) | ❌ Python deps | N/A | ❌ Node.js deps |
| **MCP native** | ✅ Yes | ❌ No | ❌ No | ✅ Yes |
| **Self-hosted** | ✅ Yes | ✅ Yes | ❌ Cloud only | ✅ Yes |
| **No cloud** | ✅ Fully | ✅ Yes | ❌ No | ✅ Yes |

> **Note on memory and speed numbers:** Previous versions of this document cited specific figures (e.g. "43-76% less memory", "1.3-1.9x faster"). These were estimates from `benchmarks/memory_results.json` and `benchmarks/latency_results.json`, not measured benchmarks against the listed competitors. They have been removed. The token efficiency figures (5-12x) are reproducible via `benchmarks/token_benchmark.py` and compare observation formats, not competitors directly.

## Detailed Comparison

### 1. Token Efficiency

| Solution | Observation Format | Relative cost |
|---------|-------------------|---------------|
| **Kovax** | A11y tree + markdown | 1.0x (baseline) |
| Browser Use | Screenshots | ~12x more |
| Firecrawl | Markdown (cloud) | ~4x more |
| Playwright MCP | Screenshots + DOM | ~10x more |

**Why Kovax is cheaper:**
- A11y tree instead of screenshots — text instead of images
- Markdown extraction — even more compact
- Stable refs instead of coordinates — fewer tokens per interaction

Reproduce: `python benchmarks/token_benchmark.py`

### 2. Memory Usage

Kovax runs as a single Rust binary embedding Servo. One process = one cookie jar (single-agent). Memory scales with open tabs in that process.

Playwright and Puppeteer launch Chromium. Older Kovax releases used CDP Chrome with per-session browser contexts; that path is removed.

Specific memory figures require measured benchmarks against each competitor and are not cited here.

### 3. Security Features

| Feature | Kovax | Browser Use | Firecrawl | Playwright MCP |
|---------|-------|-------------|-----------|----------------|
| **Default (on):** | | | | |
| HTTPS-only | ✅ | ❌ | ⚠️ | ❌ |
| Private/loopback/link-local blocked (literal + DNS + IPv6) | ✅ | ❌ | ⚠️ | ❌ |
| file:// blocked | ✅ | ❌ | ✅ | ❌ |
| JS eval gated by policy | ✅ | ❌ | ✅ | ❌ |
| Session isolation (browser contexts) | ❌ single-agent Servo | ❌ | ❌ | ✅ |
| **Opt-in (off by default):** | | | | |
| Host allowlists | ⚙️ | ❌ | ⚠️ | ❌ |
| Audit logging | ⚙️ | ❌ | ⚠️ | ❌ |
| Rate limiting | ⚙️ | ❌ | ✅ | ❌ |
| Content blocking | ⚙️ | ❌ | ⚠️ | ❌ |
| Cookie persistence | ⚙️ | ⚠️ | ❌ | ⚠️ |

**Security model:**
- Navigation is rejected when the host is private, loopback, or link-local (including IPv6 ULA/link-local/mapped), or when DNS fails or returns such an address.
- Single-agent: one process shares one cookie jar (no multi-session isolation).
- Custom extractors run only if `evaluate_js` is enabled.
- Final URL is re-checked after load (post-load / `NavigationRequest`, not CDP `Fetch.enable`).
- Audit, rate limits, content blocking, host allowlists, and cookie persistence are in the binary and off until configured.

**Known limitations:**
- DNS rebinding is not prevented.
- Subresources (scripts, images, XHR) are not request-gated.
- Content blocking applies to the `goto` URL only, not to images, scripts, or other subresources.
- Supported build target is Linux x86_64 (Servo).

### 4. Performance

Performance comparisons require measured benchmarks under identical conditions against each competitor. Previous estimates have been removed. Kovax's architectural advantages (Rust runtime, single binary, a11y tree instead of screenshots) suggest lower latency, but specific multipliers are not cited without reproducible measurements.

### 5. Deployment

| Criterion | Kovax | Browser Use | Firecrawl | Playwright MCP |
|----------|-------|-------------|-----------|----------------|
| Installation | Build or CI Artifacts (Linux / Win / macOS) | pip install | Cloud signup | npm install |
| Dependencies | Servo system libs (+ ANGLE DLLs on Windows) | Python 3.10+ | Internet | Node.js 18+ |
| Binary size | Servo embed (large) | ~50 MB | N/A | ~100 MB |
| Self-hosted | ✅ | ✅ | ❌ | ✅ |
| Offline | ✅ | ✅ | ❌ | ✅ |
| Docker | ✅ (Linux) | ✅ | ❌ | ✅ |
| HTTP auth | ✅ Bearer token | N/A | N/A | N/A |
| Health probes | ✅ /health /ready | N/A | N/A | N/A |

### 6. Use Cases

| Use Case | Kovax | Browser Use | Firecrawl | Playwright MCP |
|----------|-------|-------------|-----------|----------------|
| AI agent browsing | ✅ Optimized | ✅ | ⚠️ | ✅ |
| Web scraping | ✅ | ✅ | ✅ Optimized | ✅ |
| Form automation | ✅ | ✅ | ❌ | ✅ |
| Testing | ⚠️ | ⚠️ | ❌ | ✅ Optimized |
| Privacy-sensitive | ✅ Self-hosted | ✅ | ❌ Cloud | ✅ |

## Positioning

### Kovax MCP — who is it for?

1. **AI agents** — that need cheap observations (a11y tree instead of screenshots)
2. **Privacy-sensitive** — that need self-hosted without cloud
3. **MCP-first** — that need a native MCP server (Linux quality gate; Win/macOS via Artifacts)

### When to choose alternatives?

**Browser Use:** Already using Python ecosystem, don't need security policies.

**Firecrawl:** Need a cloud scraping API, privacy is not important.

**Playwright MCP:** Need testing (not agent browsing), already using Playwright, or need multi-context isolation.

## Measured against Playwright Chromium

Windows, 17 Dec 2026, Servo 0.9.0 (release 1.1.2). Five repeats of one URL, process already running. Figures are medians, including character counts. Kovax observation is `snapshot`. Playwright 1.66 observation is `page.aria_snapshot(mode="ai")`. Model time is not included. Each cell is Kovax / Playwright. Pages: `https://example.com/`, `https://news.ycombinator.com/`, `https://www.rust-lang.org/`, `https://en.wikipedia.org/wiki/Rust_(programming_language)`.

| Page | Open | Observe | Characters | RSS |
|------|------|---------|------------|-----|
| example.com | 29 ms / 15 ms | 25 ms / 25 ms | 118 / 1,189 | 114 / 197 MB |
| news.ycombinator.com | 243 ms / 274 ms | 18 ms / 84 ms | 6,406 / 44,027 | 135 / 234 MB |
| rust-lang.org | 125 ms / 19 ms | 38 ms / 52 ms | 1,518 / 11,490 | 165 / 227 MB |
| Wikipedia: Rust | 215 ms / 282 ms | 291 ms / 648 ms | 65,336 / 524,016 | 349 / 409 MB |

The Kovax tree was shorter on every page: 10× on example.com, 6.9× on Hacker News, 7.6× on rust-lang.org, and 8.0× on the Wikipedia article. Chromium opened example.com and rust-lang.org faster. Kovax opened Hacker News and the article faster. RSS was lower for Kovax on every page. On the Wikipedia article both processes were still growing at the fifth run, so that RSS median is not a plateau. Reproduce with `python benchmarks/servo_vs_chrome.py`.

## Benchmarks

Token benchmark: [`benchmarks/README.md`](../benchmarks/README.md). That page also has the synthetic observation-size table. The token table is a separate synthetic page, not the Playwright run above.

Token efficiency is reproducible via `python benchmarks/token_benchmark.py`.

Latency / RSS vs Playwright Chromium (optional): `python benchmarks/servo_vs_chrome.py`. Numbers are only valid for the machine and URL you measure — do not invent multipliers.

## Conclusion

**Kovax MCP** provides:
- Token-efficient observations (a11y tree + markdown vs screenshots)
- Navigation rejection for private/loopback/link-local hosts with DNS validation
- Servo embed (single-agent; one process / one cookie jar); always offscreen (`screenshot` for PNGs)
- Native CI artifacts for Linux, Windows (+ ANGLE), and macOS aarch64
- HTTP transport with bearer token auth and health probes
- Opt-in audit, rate limits, content blocking, and one-profile cookie persistence

**Not promised:** multi-session cookie isolation, Chrome-level site compatibility, competitor latency/memory multipliers without your own measured run, or Fetch-style gating of every subresource.
