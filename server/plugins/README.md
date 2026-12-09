# Plugins

Plugins are written in Lua. Each plugin lives in its own folder inside `server/plugins/`.

## Create a plugin

```
plugins/
└── MyPlugin/
    ├── plugin.lua      # required, must return the plugin table
    └── static/         # optional assets (e.g. avatar image)
```

Minimal `plugin.lua`:

```lua
---@type Plugin
local plugin = {
    name = "MyPlugin",
    version = "0.0.1",
    author = "You",
    display_avatar = "icon.gif", -- optional, file in static/
}

function plugin.on_enable()
    print("Plugin loaded!")
end

return plugin
```

## Hooks

| Hook | Description |
| --- | --- |
| `on_enable()` | Called when the plugin is loaded. |
| `on_client_connect(client)` | A client joined. |
| `on_client_disconnect(client)` | A client left. |
| `on_message(message)` | A chat message was sent. Return `true` to mark it as handled. |

The global `router` lets you call `router:get_clients()` and `router:send_message(text)`.

All available types are documented in [`types.lua`](./types.lua) (use it with a Lua language server for autocompletion).

## Disable a plugin

Prefix the folder name with `$` to disable it:

```
plugins/$MyPlugin/   # disabled
plugins/MyPlugin/    # enabled
```

Rename the folder and restart the server to toggle it.
