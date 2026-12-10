-- plugins/types.lua
-- Type definitions for the Lua language server (https://luals.github.io/). Never loaded by the server.
-- Annotate your plugin with `---@type Plugin` to get completion and diagnostics.
---@meta _


-- ============================================================================
-- Global functions
-- ============================================================================

---Asynchronous sleep. Does not block the server nor the other plugins.
---Raises an error if `seconds` is not between 0 and 60.
---@param seconds number Duration in seconds, from `0` to `60` (decimals allowed).
function sleep(seconds) end

---Runs `fn` in the background, outside of the current hook, and returns immediately.
---Use it for long-running work (games, timers, polling loops): `on_message` is awaited by the server,
---so sleeping there would block the author's chat. Errors are logged, they never crash the server.
---A spawned function runs until it returns: nothing cancels it.
---@param fn fun() Function to run in the background, called without arguments.
function spawn(fn) end

---Writes to the server logs, prefixed with `P[<plugin name>]`.
---@param ... any Values to print; they are converted to strings and separated by a tab.
function print(...) end


-- ============================================================================
-- Message
-- ============================================================================

---Passed to `Plugin.on_message`.
---@class Message
---@field content string Text of the message (1 to 254 characters).
---@field author_id string Stable identifier of the author. Safe to use as a storage key.
---@field author_uuid string Identifier of the author's **current connection**. It changes every time the client reconnects.
---@field author_name string Display name of the author.
---@field author_avatar string Avatar of the author.
---@field author_is_admin boolean Whether the author is an admin (comes from the session, it cannot be forged by the client).


-- ============================================================================
-- Client
-- ============================================================================

---A connected (or just disconnected) client, passed to `on_client_connect` / `on_client_disconnect`
---and returned by `router:get_clients()` / `router:get_client()`.
---Methods raise a Lua error if the client is already disconnected: check `is_connected` or use `pcall`.
---@class Client
---@field uuid string? Identifier of the current connection. It changes every time the client reconnects.
---@field id string? Stable identifier of the client (its login). Safe to use as a storage key.
---@field display_name string? Display name.
---@field avatar string? Avatar.
---@field is_admin boolean? Whether the client is an admin.
---@field is_muted boolean Whether the client muted itself.
---@field is_deafened boolean Whether the client deafened itself.
---@field is_force_muted boolean Whether the client is muted by the server or a plugin (`set_force_muted`).
---@field is_force_deafened boolean Whether the client is deafened by the server or a plugin (`set_force_deafened`).
---@field is_connected boolean Whether the client is still connected.
local Client = {}

---Force-mutes (`true`) or unmutes (`false`) the client. The change is sent to every client.
---@param value boolean `true` to force-mute, `false` to lift the force-mute.
function Client:set_force_muted(value) end

---Force-deafens (`true`) or undeafens (`false`) the client. The change is sent to every client.
---@param value boolean `true` to force-deafen, `false` to lift the force-deafen.
function Client:set_force_deafened(value) end

---Sends a plugin event to this client's frontend only. The server fills in the plugin name.
---Raises an error if `value` holds a function or userdata.
---@param value any JSON-compatible value (table, string, number, boolean), delivered as a `plugin_event`.
function Client:send_plugin_event(value) end

---Sends a chat message (as the plugin) to this client only.
---@param message string Text of the message. Supports internal images (`https://internal/plugins/<name>/<file>`).
function Client:send_message(message) end

---Kicks the client.
function Client:disconnect() end


-- ============================================================================
-- Plugin
-- ============================================================================

---The table a `plugin.lua` must return. Hooks are optional.
---@class Plugin
---@field name string Unique identifier: letters, digits, `_` and `-`, 64 characters max. Used in asset URLs and as the storage file name.
---@field version string Plugin version (free form, semver recommended).
---@field author string Plugin author.
---@field description? string Short description of what the plugin does.
---@field display_name? string Name shown for the messages the plugin sends (defaults to `name`).
---@field display_avatar? string File name inside the plugin's `static/` folder, shown as the avatar of its messages.
---@field client_script? string File name (inside the plugin's `static/` folder) of an ES module the frontend loads for
---every client in the room, e.g. `"index.js"`. It is served at `/plugins/<name>/<client_script>`, must
---`export const Plugin` (see `type.d.ts`) and runs with the full privileges of the frontend: ship only code you trust.
---Talk to it with `Client:send_plugin_event`; its events come back through `on_plugin_event`.
---@field folder? string Name of the plugin's folder. Filled in by the server, read-only.
---
---Called once, right after the plugin is loaded. Synchronous: keep it short, do not `sleep`.
---@field on_enable? fun()
---
---Called when a client joined. Runs in the background: it may `sleep`.
---@field on_client_connect? fun(client: Client)
---
---Called when a client left. Runs in the background: it may `sleep`. The client is already disconnected:
---calling its methods raises an error.
---@field on_client_disconnect? fun(client: Client)
---
---Called for every chat message, for every plugin, one after the other. **Awaited by the server** before the
---message is delivered: do not `sleep` for long in it (use `spawn`). Return `true` to mark the message as
---handled, which hides it from the chat; `false` or `nil` lets it through. Returning `true` does not stop
---the other plugins from seeing the message.
---@field on_message? fun(message: Message): boolean?
---
---Called when a client's frontend sends a plugin event addressed to this plugin (and only this one).
---`content` comes from a client: **validate it**. Runs in the background.
---`client_uuid` is the sender's current connection uuid: use `router:get_client(client_uuid)`.
---@field on_plugin_event? fun(content: any, client_uuid: string)


-- ============================================================================
-- Router
-- ============================================================================

---The room. One single instance, available as the global `router`.
---@class Router
local Router = {}

---All the connected clients.
---@return table<string, Client> clients Clients indexed by their **connection uuid** (`Client.uuid`), not by `Client.id`.
function Router:get_clients() end

---@param uuid string Connection uuid of the client (`Client.uuid` or `Message.author_uuid`).
---@return Client? client The client with this uuid, or `nil` if not connected.
function Router:get_client(uuid) end

---Sends a chat message (as the plugin) to the whole room.
---@param message string Text of the message. Supports internal images (`https://internal/plugins/<name>/<file>`).
function Router:send_message(message) end

---@type Router
router = nil


-- ============================================================================
-- Store
-- ============================================================================

---Persistent storage of the plugin, kept between restarts in `plugins/.data/<name>.json`.
---Each plugin only sees its own data. One single instance, available as the global `store`.
---@class Store
local Store = {}

---Persists `value` under `key`, replacing the previous value.
---@param key string Namespace your keys (`"user:" .. id`) if you store several kinds of data.
---@param value table Must be JSON-serializable: no functions nor userdata.
function Store:save(key, value) end

---@param key string Key given to `save`.
---@return table? value The saved table, or `nil` when the key does not exist.
function Store:load(key) end

---@type Store
store = nil
