# Bundled vendor constraints

These seven JSON files contain the functional constraints of the published Pi v1.8.0 and Antigravity CLI schemas. `pi-mcp.json` is not compiled as a validator: PI-MCP-007 reads its property names, because Pi keeps unknown `mcp.json` fields at load time and the published schema is closed only so that editors flag them. Prose annotations were removed. Property names and validation keywords are preserved.

`sources.json` records each primary URL, original response SHA-256, normalized constraint SHA-256 and verification date. No user-supplied schema is fetched or compiled. The `jsonschema` dependency has network and file resolution features disabled.

Pi's source is published in [earendil-works/pi at v1.8.0](https://github.com/earendil-works/pi/tree/v1.8.0); its MIT license is included in `PI-LICENSE`. Antigravity's settings and plugin constraints are published by Google at the URLs in `sources.json`. No license for those published schemas is asserted here.

`PI-LICENSE` is upstream's `LICENSE` at v1.8.0 with one line added. That file reads `Copyright (c) 2026 Earendil Inc.` from v1.7.0 on. Through v1.6.1 it read `Copyright (c) 2025 Mario Zechner`; upstream replaced that line on 2026-11-26 and did not add a second one. The four Pi schemas were added upstream on 2026-10-08, under the earlier notice, and were first bundled here from v1.4.0. The MIT terms require the copyright notice to stay with copies, so `PI-LICENSE` carries both notices, the current one first. The permission text is the same at every tag.

The adjacent `grok_contract.json` is an agnix-authored translation of public parser field contracts and current documentation. Its provenance is [NATIVE-TOOL-CONTRACTS.md](../../../../../knowledge-base/NATIVE-TOOL-CONTRACTS.md); it is not an upstream JSON Schema.

The normalized constraint SHA-256 is the SHA-256 of the bundled file as stored. An annotation keyword (`title`, `description`, `default`, `examples`, `$comment`) is removed only where it is a keyword of a schema object. A key of `properties`, `patternProperties` or `$defs` is a name and stays, such as the Antigravity `title` setting and its `$defs/title` entry. A test in `rules/tool_contract.rs` checks that every local `$ref` in a bundle resolves and that this setting is still constrained.
