-- plugins/types.lua
---@meta _


---@param seconds number
function sleep(seconds) end

---@class Message
---@field content string
---@field author_id string
---@field author_uuid string This value is unique to a single instance; if a client disconnects, this value will change the next time the client reconnects.
---@field author_name string
---@field author_avatar string
---@field author_is_admin boolean

---@class Client
---@field uuid string? This value is unique to a single instance; if a client disconnects, this value will change the next time the client reconnects.
---@field id string?
---@field display_name string?
---@field avatar string? 
---@field is_admin boolean?
---@field is_muted boolean
---@field is_deafened boolean
---@field is_force_muted boolean
---@field is_force_deafened boolean
---@field is_connected boolean
local Client = {}

---@param value boolean
function Client:set_force_muted(value) end
---@param value boolean
function Client:set_force_deafened(value) end
---@param value any JSON-compatible value, delivered to this client's frontend as a `plugin_event`
function Client:send_plugin_event(value) end
---@param message string
function Client:send_message(message) end
function Client:disconnect() end


---@class Plugin
---@field name string
---@field description? string
---@field version string
---@field author string
---@field on_enable? fun()
---@field display_name? string Display Name for message
---@field display_avatar? string Filename in static/
---@field on_client_connect? fun(client: Client)
---@field on_client_disconnect? fun(client: Client)
---@field on_message? async fun(message: Message): boolean
---@field on_plugin_event? fun(content: any, client_uuid: string) Called when a client's frontend sends a plugin event addressed to this plugin. `content` is the JSON value sent, `client_uuid` the sender's current connection uuid (see `Client.uuid`).


---@class Router
local Router = {}

---@return table<string, Client>
function Router:get_clients() end

---@param uuid string
---@return Client? client The client with this uuid, or nil if not connected
function Router:get_client(uuid) end

---@param message string
function Router:send_message(message) end

---@type Router 
router = nil


---@class Store
local Store = {}

---@param key string
---@param value table
function Store:save(key, value) end

---@param key string
function Store:load(key) end 

---@type Store
store = nil