---
id: cdx-cfg-036
title: "CDX-CFG-036: Invalid MCP Header Helper Environment Grant"
sidebar_label: "CDX-CFG-036"
description: "agnix rule CDX-CFG-036 checks for invalid mcp header helper environment grant in codex cli files. Severity: HIGH. See examples and fix guidance."
keywords: ["CDX-CFG-036", "invalid mcp header helper environment grant", "codex cli", "validation", "agnix", "linter"]
---

## Summary

- **Rule ID**: `CDX-CFG-036`
- **Severity**: `HIGH`
- **Category**: `Codex CLI`
- **Normative Level**: `MUST`
- **Auto-Fix**: `No`
- **Verified On**: `2026-12-05`

## Applicability

- **Tool**: `codex`
- **Version Range**: `>=0.174.0`
- **Spec Revision**: `unspecified`

## Evidence Sources

- https://github.com/openai/codex/blob/rust-v0.174.0/codex-rs/config/src/mcp_header_helper.rs
- https://github.com/openai/codex/blob/rust-v0.174.0/codex-rs/config/src/mcp_header_helper_tests.rs
- https://github.com/openai/codex/blob/rust-v0.174.0/codex-rs/config/src/state.rs
- https://learn.chatgpt.com/docs/config-schema.json

## Test Coverage Metadata

- Unit tests: `true`
- Fixture tests: `true`
- E2E tests: `false`

## Examples

The following examples demonstrate what triggers this rule and how to fix it.

### Invalid

```toml
# ~/.codex/config.toml
[mcp_servers.gateway]
url = "https://example.com/mcp"
http_headers_helper = "./mcp-headers"
http_headers_helper_env_vars = ["CORP_TOKEN_HOME"]
```

### Valid

```toml
# ~/.codex/config.toml
[mcp_servers.gateway]
url = "https://example.com/mcp"
http_headers_helper = "/usr/local/bin/mcp-headers"
http_headers_helper_env_vars = ["CORP_TOKEN_HOME"]
```
