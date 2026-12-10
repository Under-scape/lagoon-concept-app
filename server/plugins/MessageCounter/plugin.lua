---@type Plugin
local plugin = {
    name = "MessageCounter",
    version = "0.0.1",
    author = "TheDreWen"
}

function plugin.on_enable()
    print("Plugin loaded!")

    print();
end

return plugin