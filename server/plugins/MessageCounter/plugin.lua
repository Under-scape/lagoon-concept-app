---@type Plugin
local plugin = {
    name = "MessageCounter",
    version = "0.0.1",
    author = "TheDreWen"
}

function plugin.on_enable()
    print("Plugin loaded!")
end

function plugin.on_message(message)
    
end

return plugin