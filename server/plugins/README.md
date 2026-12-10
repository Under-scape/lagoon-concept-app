# Plugins

Plugins are written in Lua (via [mlua](https://github.com/mlua-rs/mlua)). Each plugin lives in its own folder inside `plugins/` and is loaded once, when the server starts.

> **Security:** plugins can use `io` and `os` (including `os.execute`) and run with the permissions of the server process. Only install plugins you trust.

## Table of contents

- [Quick start](#quick-start)
- [Folder layout](#folder-layout)
- [Plugin table](#plugin-table)
- [Hooks](#hooks)
- [Globals and API](#globals-and-api)
- [Client script](#client-script-frontend-injection)
- [Modals](#modals-client-script)
- [Plugin events](#plugin-events-backend--frontend) ([frontend → backend](#plugin-events-frontend--backend))
- [Persistent storage](#persistent-storage)
- [Static assets](#static-assets)
- [Enable / disable a plugin](#enable--disable-a-plugin)
- [Execution model and limits](#execution-model-and-limits)
- [Editor support](#editor-support)
- [Examples](#examples)
- [Troubleshooting](#troubleshooting)

## Quick start

1. Create `plugins/MyPlugin/plugin.lua`.
2. Paste the minimal plugin below.
3. Restart the server. The logs should show `Plugin 'MyPlugin' ... loaded !`.

```lua
---@type Plugin
local plugin = {
    name = "MyPlugin",
    version = "0.0.1",
    author = "You",
}

function plugin.on_client_connect(client)
    router:send_message("Welcome, " .. client.display_name .. "!")
end

return plugin
```

## Folder layout

```
plugins/
├── .data/               # persistent storage, created automatically (see below)
├── types.lua            # type definitions for your editor
├── MyPlugin/
│   ├── plugin.lua       # required, must return the plugin table
│   └── static/          # optional public assets (avatar, images...)
└── $DisabledPlugin/     # a leading "$" disables the plugin
```

Folders starting with `.` are ignored.

## Plugin table

`plugin.lua` must `return` a table with the following fields:

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `name` | `string` | yes | Unique identifier. Only letters, digits, `_` and `-`, max 64 characters. Used in asset URLs and as the storage file name. |
| `version` | `string` | yes | Plugin version (free form, semver recommended). |
| `author` | `string` | yes | Plugin author. |
| `description` | `string` | no | Short description of what the plugin does. |
| `display_name` | `string` | no | Name shown for the messages the plugin sends. |
| `display_avatar` | `string` | no | File name inside `static/`, shown as the avatar of the plugin's messages. |
| `client_script` | `string` | no | File name inside `static/` of an ES module the frontend loads for every client (e.g. `"index.js"`). See [Client script](#client-script-frontend-injection). |

A plugin that misses a required field, has an invalid `name` or fails to load is skipped, and the error is written in the server logs. Other plugins are not affected.

## Hooks

Hooks are optional functions stored on the plugin table.

| Hook | Arguments | Description |
| --- | --- | --- |
| `on_enable()` | none | Called once, right after the plugin is loaded. |
| `on_client_connect(client)` | [`Client`](#client) | A client joined. |
| `on_client_disconnect(client)` | [`Client`](#client) | A client left. |
| `on_message(message)` | [`Message`](#message) | A chat message was sent. Return `true` to mark it as handled, `false` (or nothing) otherwise. |
| `on_plugin_event(content, client_uuid)` | `any`, `string` | A client's frontend sent a [plugin event](#plugin-events-frontend--backend) to this plugin. |

Notes:

- Errors thrown inside a hook are caught and logged (`P[<name>] Error in <hook> : ...`); they never crash the server.
- `on_message` is called for **every** plugin, one after the other. The message is considered handled if **at least one** plugin returned `true`; returning `true` does not prevent the other plugins from seeing the message.
- `on_client_connect`, `on_client_disconnect` and `on_plugin_event` run in the background, so a slow hook (e.g. using `sleep`) does not block the server or the other plugins.

### Message

Passed to `on_message`.

| Field | Type | Description |
| --- | --- | --- |
| `content` | `string` | Text of the message. |
| `author_id` | `string` | Stable identifier of the author. Safe to use as a storage key. |
| `author_uuid` | `string` | Identifier of the author's **current connection**. It changes every time the client reconnects. |
| `author_name` | `string` | Display name of the author. |
| `author_avatar` | `string` | Avatar of the author. |
| `author_is_admin` | `boolean` | Whether the author is an admin. |

### Client

Passed to `on_client_connect` / `on_client_disconnect`, and returned by `router:get_clients()`.

| Field | Type | Description |
| --- | --- | --- |
| `uuid` | `string?` | Identifier of the current connection (changes on reconnect). |
| `id` | `string?` | Stable identifier of the client. |
| `display_name` | `string?` | Display name. |
| `avatar` | `string?` | Avatar. |
| `is_admin` | `boolean?` | Whether the client is an admin. |
| `is_muted` / `is_deafened` | `boolean` | State chosen by the client. |
| `is_force_muted` / `is_force_deafened` | `boolean` | State enforced by the server/a plugin. |
| `is_connected` | `boolean` | Whether the client is still connected. |

Methods (they raise a Lua error if the client is already disconnected):

| Method | Description |
| --- | --- |
| `client:set_force_muted(value)` | Force-mute (`true`) or unmute (`false`) the client. |
| `client:set_force_deafened(value)` | Force-deafen (`true`) or undeafen (`false`) the client. |
| `client:send_plugin_event(value)` | Sends a [plugin event](#plugin-events-backend--frontend) to this client only. |
| `client:disconnect()` | Kick the client. |

## Globals and API

Each plugin gets these globals. `router`, `print`, `sleep` and `spawn` are available while `plugin.lua` is loading (so `spawn = spawn` in a top-level table works); `store` is only available from `on_enable` on.

| Global | Description |
| --- | --- |
| `router:get_clients()` | Returns a table of all clients, **indexed by `uuid`**. |
| `router:get_client(uuid)` | Returns the [`Client`](#client) with this `uuid`, or `nil` if no such client is connected. |
| `router:send_message(text)` | Sends a chat message (as the plugin) to the room. Supports [internal images](#using-a-plugin-image-inside-a-message). |
| `store:save(key, value)` | Persists `value` (a table) under `key`. See [Persistent storage](#persistent-storage). |
| `store:load(key)` | Returns the table saved under `key`, or `nil`. |
| `print(...)` | Writes to the server logs, prefixed with `P[<name>]`. |
| `sleep(seconds)` | Asynchronous sleep, `0` to `60` seconds. Does not block other plugins. |
| `spawn(fn)` | Runs the Lua function `fn` in the background and returns immediately. Use it for long-running loops (see [Execution model](#execution-model-and-limits)). Errors are logged as `P[<name>] Error in spawn : ...`. |

## Client script (frontend injection)

A plugin can run code in every client's browser by declaring `client_script` in its plugin table:

```lua
local plugin = {
    name = "MyPlugin",
    version = "1.0.0",
    author = "me",
    client_script = "index.js", -- plugins/MyPlugin/static/index.js
}
```

**How it works**

1. The room API (`GET /api/room`) lists each plugin with its `client_script` (`null` if none).
2. Once the WebSocket is open, the frontend `import()`s `/plugins/<name>/<client_script>?v=<version>` as an ES module, for every plugin that declares one. The `version` in the URL busts the browser and CDN caches: **bump the plugin `version` whenever its client script changes**, or clients may keep running the old script.
3. The module must `export const Plugin`, an object with the contract below. The host injects `sendPluginEvent`, then calls `onEnable()`.
4. From then on, [`client:send_plugin_event`](#plugin-events-backend--frontend) calls reach `onPluginEvent`, and `sendPluginEvent` reaches the Lua `on_plugin_event` hook ([frontend → backend](#plugin-events-frontend--backend)).

| Member | Required | Description |
| --- | --- | --- |
| `identifier` | yes | Must equal the plugin `name`. Events are routed to the script by this value. |
| `onEnable()` | no | Called once, right after loading and after `sendPluginEvent` is injected. |
| `onPluginEvent(content)` | no | Called for each event the plugin sends to this client. `content` is the value given to `send_plugin_event`. |
| `sendPluginEvent(content)` | injected | Sends `content` to the plugin's `on_plugin_event` hook. Do not implement it; it throws if the WebSocket is unusable. |
| `sendModal(title, modal)` | injected | Displays a [modal](#modals-client-script) to the user. Do not implement it. |
| `closeModal()` | injected | Closes the modal currently displayed. Do not implement it. |

```js
/** @type {import('../../type').Plugin} */
export const Plugin = {
    identifier: "MyPlugin",
    onEnable() {
        console.log("MyPlugin loaded");
    },
    onPluginEvent(content) {
        if (content.event === "ping") this.sendPluginEvent({ event: "pong" });
    },
};
```

- The script file is served from `static/`, so it is **public** like any other static asset.
- **Security:** the script runs in every client's page with the full privileges of the frontend (session, DOM, cookies, the WebSocket). Only ship code you trust and never load third-party scripts you do not control.
- In `plugins/type.d.ts`, the `Plugin` interface gives you typing and autocompletion (`@type` as above).
- The script is loaded once per page load; changes require a page refresh (and a server restart for the Lua side).
- A script that fails to load is not isolated yet: it can break the plugin initialization for the whole page. Test it before deploying.

## Modals (client script)

A client script can display a modal with `this.sendModal(title, modal)` and close it with `this.closeModal()` (both injected by the host, like `sendPluginEvent`). Calling `sendModal` again replaces the modal currently displayed.

A `Modal` has these fields (types are declared in [`type.d.ts`](./type.d.ts)):

| Field | Type | Description |
| --- | --- | --- |
| `compo` | `(ModalButton \| ModalInput \| ModalButtonSection \| ModalText)[]` | Elements displayed from top to bottom. |
| `submit_label` | `string` | Optional. Text of the submit button. Defaults to "Submit". |
| `on_submit` | `() => void` | Optional. Called when the user submits the modal. |

Element types:

| Type | Shape | Description |
| --- | --- | --- |
| `ModalButton` | `{ type: 'button', title, on_click? }` | A button. `on_click(event)` is called on click. |
| `ModalInput` | `{ type: 'input', label?, input_type?, placeholder?, value?, on_change? }` | A text field. `input_type` is `'text'` (default), `'password'` or `'email'`. `on_change(event)` is called on each change; `event.target` is the input element (`event.target.value`). |
| `ModalButtonSection` | `{ type: 'button_section', content: ModalButton[] }` | Buttons displayed side by side on one row. |
| `ModalText` | `{ type: 'text', content: string }` | A plain text paragraph. |

```js
/** @type {import('../../type').Plugin} */
export const Plugin = {
    identifier: "MyPlugin",
    onEnable() {
        let name = "";
        this.sendModal("Welcome", {
            submit_label: "Send",
            on_submit: () => this.sendPluginEvent({ event: "name", name }),
            compo: [
                { type: "text", content: "Please enter your name." },
                { type: "input", label: "Name", placeholder: "Your name", on_change: (e) => (name = e.target.value) },
                { type: "button", title: "Say hi", on_click: () => console.log("hi") },
                { type: "button_section", content: [{ type: "button", title: "Yes" }, { type: "button", title: "No" }] }, // one row of two buttons
            ],
        });
    },
};
```

- Callbacks run in the client's browser, so validate anything you forward to the backend with `sendPluginEvent` in `on_plugin_event`.

## Plugin events (backend → frontend)

A plugin can push arbitrary data to a client's frontend with `client:send_plugin_event(value)`. `value` can be any
JSON-compatible Lua value (table, string, number, boolean). The client receives this WebSocket message:

```json
{
  "kind": "plugin_event",
  "data": {
    "plugin": "MyPlugin",
    "content": { "any": "json" }
  },
  "transaction_uuid": "..."
}
```

- `plugin` is filled in by the server with the plugin's `name`; a plugin cannot send events in the name of another one. The frontend uses it to route the event to the right plugin code.
- `content` is the converted `value`, with no schema enforced: agree on a format with your frontend code (e.g. `{ event = "poll_started", ... }`).
- The event goes to **one client**. To reach everybody, loop over `router:get_clients()`.
- Lua tables are converted to JSON objects or arrays; functions and userdata cannot be sent and raise an error.

```lua
function plugin.on_client_connect(client)
    client:send_plugin_event({ event = "welcome", motd = "Hello!" })
end
```

## Plugin events (frontend → backend)

A client's frontend can send data to a plugin. The server receives this WebSocket message:

```json
{
  "kind": "plugin_event",
  "data": {
    "plugin": "MyPlugin",
    "content": { "any": "json" }
  }
}
```

The server calls the `on_plugin_event(content, client_uuid)` hook of the plugin named in `plugin`, and only that one.

| Argument | Type | Description |
| --- | --- | --- |
| `content` | `any` | The JSON `content` converted to a Lua value (table, string, number, boolean). No schema is enforced: **validate it**, it comes from a client. |
| `client_uuid` | `string` | Identifier of the sender's current connection. Use `router:get_clients()[client_uuid]` to get the [`Client`](#client) (e.g. to check `is_admin` or to answer with `send_plugin_event`). |

- If no plugin has that name, or it has no `on_plugin_event` hook, the event is silently ignored.
- The hook runs in the background; errors are logged (`P[<name>] Error in on_plugin_event : ...`).
- The hook returns nothing; to answer, use `client:send_plugin_event(value)`.

```lua
function plugin.on_plugin_event(content, client_uuid)
    if type(content) ~= "table" or content.event ~= "ping" then return end
    local client = router:get_clients()[client_uuid]
    if client then
        client:send_plugin_event({ event = "pong" })
    end
end
```

## Persistent storage

`store` keeps data between restarts. Each plugin has its own JSON file, `plugins/.data/<name>.json`, so plugins cannot read each other's data through `store`.

```lua
-- values must be tables
store:save("user:42", { value = 3, last_seen = "today" })

local data = store:load("user:42") -- { value = 3, last_seen = "today" } or nil
if data then
    print(data.value)
end
```

Things to know:

- Values must be **tables** (they are serialized to JSON, so functions and userdata are not supported).
- `store:load` returns `nil` when the key does not exist.
- The storage is shared by the whole plugin: namespace your keys (`"user:" .. id`) if you store several kinds of data.
- Renaming a plugin's `name` means losing access to its previous data (the file is named after it).
- Mount `plugins/.data` as a volume if you run in Docker and want to keep the data.

## Static assets

Everything a plugin puts in its `static/` folder is served publicly by the API at:

```
/plugins/<name>/<file>
```

where `<name>` is the `name` field declared in `plugin.lua` (not the folder name). For example, a file at
`plugins/MyPlugin/static/icon.gif` is reachable at `/plugins/MyPlugin/icon.gif`. This is how `display_avatar`
is turned into a usable image URL automatically.

> Anything in `static/` is public. Never put secrets there.

### Using a plugin image inside a message

To embed one of your plugin's static files as an inline image in a chat message (e.g. the `text` sent through
`router:send_message(text)`), prefix the path with `https://internal` instead of the real server URL:

```
https://internal/plugins/MyPlugin/icon.gif
```

The frontend recognizes `https://internal/...` as pointing to this same server and renders it directly as an
`<img>` (it strips the `https://internal` part and keeps the rest as a relative path). This avoids hardcoding
the server's real domain/IP, which can differ between development and production.

## Enable / disable a plugin

Prefix the folder name with `$` to disable it:

```
plugins/$MyPlugin/   # disabled
plugins/MyPlugin/    # enabled
```

Rename the folder and restart the server to toggle it. Plugins are never hot-reloaded: **any change to a `plugin.lua` requires a restart.**

## Execution model and limits

- Every plugin runs in its **own Lua state**: globals and variables are not shared between plugins.
- Each Lua state is limited to **150 MB** of memory.
- `sleep` accepts at most 60 seconds per call.
- Hooks are asynchronous, but **`on_message` is awaited by the server** before the message is delivered: a long `sleep` there delays the author's own messages. `on_client_connect`, `on_client_disconnect` and `on_plugin_event` run in the background and can sleep freely.
- To run something long from `on_message` (e.g. a game started by a chat command), call `spawn(function() ... end)` and return right away. A spawned function keeps running until it returns: nothing cancels it, so check your own "still running" flag in loops.
- Everything running in the same plugin shares one Lua state: tasks interleave only at asynchronous calls (`sleep`, `client:send_message`, `client:set_force_muted`, `router:get_clients`...), never in the middle of plain Lua code.
- `on_enable` is synchronous and runs while the server starts; keep it short (no `sleep`).
- Plugins are not sandboxed (see the security note at the top).

## Editor support

[`types.lua`](./types.lua) declares every type and global above, and `.luarc.json` already points the
[Lua language server](https://luals.github.io/) to it. Annotate your plugin with `---@type Plugin` to get
autocompletion and diagnostics for hooks, `router`, `store`, `Client` and `Message`.

For [client scripts](#client-script-frontend-injection), [`type.d.ts`](./type.d.ts) declares the `Plugin` interface the module must export.

## Examples

| Plugin | What it shows |
| --- | --- |
| [`helloworld`](./helloworld/plugin.lua) | Minimal plugin: `on_enable`, `on_client_connect`, `router:send_message`. |
| [`MessageCounter`](./MessageCounter/plugin.lua) | `on_message`, chat commands (`!count`) and persistent `store`. |
| [`$AdminApproval`](./$AdminApproval/plugin.lua) | Disabled by default. Force-mutes new clients until an admin sends `!accept <uuid>` (or `!refuse <uuid>` to kick), with a `static/` avatar. |

A chat command usually looks like this:

```lua
function plugin.on_message(message)
    if message.content == "!ping" then
        router:send_message("pong")
        return true -- handled
    end
    return false
end
```

Restrict a command to admins by checking `message.author_is_admin`.

## Troubleshooting

| Symptom | Likely cause |
| --- | --- |
| Plugin does not appear in the logs | Folder starts with `$` or `.`, or has no `plugin.lua`. |
| `Plugin '<folder>' must contain a name/version/author!` | A required field is missing in the returned table. |
| `has an invalid name` | `name` contains characters other than letters, digits, `_` and `-`, or is longer than 64 characters. |
| Static file returns 404 | The URL uses the folder name instead of the plugin `name`, or the file is not in `static/`. |
| Changes have no effect | The server was not restarted. |
| `Error in on_message : ...` in logs | Lua error in your hook; the message is shown with the failing line. |
