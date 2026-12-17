# Servo Compatibility Testing

Honest compatibility assessment of Kovax MCP (Servo backend) against the top-100 most popular websites.

## Overview

This document provides a realistic assessment of what works and what doesn't when using Kovax MCP with popular websites. Unlike other browser automation tools that claim full compatibility, we acknowledge Servo's limitations and provide concrete test results.

## Methodology

### Test Categories

We test websites across multiple categories:

1. **Static Content Sites** - News, blogs, documentation
2. **Dynamic Content Sites** - SPAs, social media
3. **Complex JavaScript Sites** - Web apps, dashboards
4. **Media-Heavy Sites** - Video, image galleries
5. **E-commerce Sites** - Product pages, checkout flows
6. **Authentication-Required Sites** - Login flows, sessions

### Test Criteria

For each website, we evaluate:

| Criterion | Description | Weight |
|-----------|-------------|--------|
| **Page Load** | Can the page load without errors? | Critical |
| **Content Extraction** | Can we extract meaningful content via `markdown`/`snapshot`? | High |
| **Navigation** | Can we navigate within the site? | High |
| **Form Interaction** | Can we fill and submit forms? | Medium |
| **Dynamic Content** | Does JavaScript-heavy content render? | Medium |
| **Media Rendering** | Do images/videos load? | Low |

### Status Definitions

- ✅ **Fully Compatible** - All core features work as expected
- ⚠️ **Partial** - Basic functionality works, some features missing
- ❌ **Not Compatible** - Page fails to load or extract content
- 🔒 **Requires Auth** - Cannot test without credentials

## Test Results

### Summary

**Last Updated:** 2026-12-17  
**Servo Version:** 0.9.0  
**Kovax Release:** 1.1.2  
**Test Environment:** Linux x86_64, Ubuntu 24.04  
**Network:** Testing conducted through VPN due to regional restrictions - **speed results will be significantly slower than real-world measurements**

| Status | Count | Percentage |
|--------|-------|------------|
| ✅ Fully Compatible | TBD | TBD% |
| ⚠️ Partial | TBD | TBD% |
| ❌ Not Compatible | TBD | TBD% |
| 🔒 Requires Auth | TBD | TBD% |
| **Total** | **100** | **100%** |

### Detailed Results

See [results.md](results.md) for the complete table of all 100 websites tested.

## Known Limitations

### Servo Backend Limitations

1. **JavaScript Support**
   - Servo has incomplete ES2015+ support
   - Some modern frameworks (React 18+, Vue 3) may not render fully
   - Web Components support is partial

2. **CSS Support**
   - Grid layout support is experimental
   - Some CSS animations may not work
   - Complex flexbox layouts may render incorrectly

3. **Media Support**
   - Video playback is limited (no DRM support)
   - Some image formats may not render
   - WebRTC is not supported

4. **Storage APIs**
   - LocalStorage and SessionStorage work
   - IndexedDB support is incomplete
   - Service Workers not supported

5. **Performance**
   - Large DOM trees (>10k elements) may be slow
   - Memory usage can spike on complex pages
   - No hardware acceleration (software rendering only)

## Testing Script

Run the compatibility test suite:

```bash
# Test all 100 sites
python scripts/test_compatibility.py --all

# Test specific category
python scripts/test_compatibility.py --category news

# Test single site
python scripts/test_compatibility.py --url https://example.com

# Export results to JSON
python scripts/test_compatibility.py --all --output results.json
```

## Contributing

To add a website to the test list:

1. Add the URL to `config/test_sites.toml`
2. Run the test suite
3. Submit a PR with updated results

## Reproducibility

All tests are reproducible. To verify results:

1. Build Kovax MCP from source
2. Run the test suite on the same environment
3. Compare results with published table

**Note:** Results may vary based on:
- Network conditions
- Server-side changes to websites
- Servo updates
- Kovax version

## Updates

This table is updated:
- With each major Kovax release
- When Servo releases a new version
- Quarterly (minimum)
- When users report issues

## Feedback

Found a site that's misclassified? Have a suggestion? 

- Open an issue: [GitHub Issues](https://github.com/MrKamura/kovax-browser-mcp/issues)
- Include: URL, expected behavior, actual behavior, error messages

## License

This compatibility assessment is part of Kovax MCP and is licensed under MIT.