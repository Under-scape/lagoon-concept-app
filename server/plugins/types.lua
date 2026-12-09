-- plugins/types.lua
---@meta _

---@class User
---@field id string
---@field display_name string
---@field avatar string
---@field is_admin boolean

---@class Plugin
---@field name string
---@field version string
---@field author string
---@field on_enable? fun()
---@field on_client_connect? fun(client: User)