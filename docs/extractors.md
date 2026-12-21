# Extractors

`extract` pulls structured data from the current page. `extract_list` names the extractors the server will run.

Built-in extractors do not need `evaluate_js`:

| Extractor | Description |
|-----------|-------------|
| `links` | All links with href, text, rel |
| `forms` | All forms with input fields |
| `tables` | All tables as row arrays |
| `meta` | Page metadata (title, OG, description) |
| `headings` | All h1-h6 headings |
| `images` | All images with src, alt, dimensions |
| `scripts` | Script sources and inline count |

Custom extractors run JavaScript and stay blocked until `allow_evaluate_js` is on. A custom extractor cannot skip that gate by reusing a built-in name.

Define them in a config file. See [`configuration.md`](configuration.md).

```toml
[[extractor]]
name = "prices"
description = "Extract product prices"
script = "(() => [...document.querySelectorAll('.price')].map(el => el.textContent.trim()))()"
url_pattern = "*.shop.com/*"
```

Use via MCP:

```
extract_list → see available extractors
extract(extractor="links") → run on current page
```
