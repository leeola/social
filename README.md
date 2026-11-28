# social

## Headless control

The GUI can be driven without a display in two ways. Both address UI elements by their `.slint`
id in the form `Component::element-id`, such as `Composer::send-button`. The ids are compiled in
because `.cargo/config.toml` sets `SLINT_EMIT_DEBUG_INFO`.

### Scripted tests

`cargo test -p social_gui` runs the UI tests in `gui/tests/ui.rs`. The harness in
`gui/tests/support.rs` drives the real window in-process through Slint's testing backend with
simulated clicks and key presses under mock time. Each test writes PNG snapshots to
`target/tmp/snapshots/<test>/`.

### Live MCP server

```sh
SLINT_MCP_PORT=9315 SLINT_BACKEND=headless cargo run -p social_gui --features slint/mcp
```

This runs the app with no window and serves Slint's embedded MCP server at
`http://127.0.0.1:9315/mcp`, which `.mcp.json` registers as the `social` server. The `mcp`
feature is only enabled on the command line, so regular builds do not include the server.

The server's tools include `list_windows`, `get_element_tree`, `find_elements_by_id`,
`click_element`, `dispatch_key_event`, `set_element_value`, and `take_screenshot`.
