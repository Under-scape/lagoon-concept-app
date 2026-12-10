# Plugins

Plugins are written in Lua. Each plugin lives in its own folder inside `plugins/`.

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

## Static assets

Everything a plugin puts in its `static/` folder is served publicly by the API at:

```
/plugins/<name>/<file>
```

where `<name>` is the `name` field declared in `plugin.lua` (not the folder name). For example, a file at
`plugins/MyPlugin/static/icon.gif` is reachable at `/plugins/MyPlugin/icon.gif`. This is how `display_avatar`
is turned into a usable image URL automatically.

### Using a plugin image inside a message

To embed one of your plugin's static files as an inline image in a chat message (e.g. the `text` sent through
`router:send_message(text)`), prefix the path with `https://internal` instead of the real server URL:

```
https://internal/plugins/MyPlugin/icon.gif
```

The frontend recognizes `https://internal/...` as pointing to this same server and renders it directly as an
`<img>` (it strips the `https://internal` part and keeps the rest as a relative path). This avoids hardcoding
the server's real domain/IP, which can differ between development and production.

## Disable a plugin

Prefix the folder name with `$` to disable it:

```
plugins/$MyPlugin/   # disabled
plugins/MyPlugin/    # enabled
```

Rename the folder and restart the server to toggle it.
