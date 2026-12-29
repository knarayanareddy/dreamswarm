# Example: Model Context Protocol (MCP) Integration (Design Proposal) 🔌

> **Status: not implemented.** DreamSwarm does not ship an MCP client today, and there is no
> `mcp_servers` configuration section or `src/query/mcp/` module. This page describes a
> proposed extension, not current behavior.

## Concept
MCP would let DreamSwarm discover tools from an external MCP-compliant server and expose them
alongside the built-in tools.

## Proposed shape
1. **Config**: an `mcp_servers` list in `~/.dreamswarm/config.toml` with name and URL.
2. **Client**: a new module that speaks JSON-RPC to each server and lists its tools.
3. **Bridge**: wrap each remote tool as a `crate::tools::Tool` implementation so it goes
   through the same `PermissionGate` (`src/runtime/permissions.rs`) and audit path.
4. **Registration**: add the bridged tools in `ToolRegistry::default_phase1` or a new
   registry method in `src/tools/mod.rs`.

## Related
- Custom tool example: [`examples/custom_tool`](../custom_tool/README.md)
- Tool trait: `src/tools/mod.rs`
