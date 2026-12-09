---@type Plugin
local plugin = {
    name = "HelloWorld",
    version = "0.0.1",
    author = "TheDreWen",
}

function plugin.on_enable() 
    print("Plugin loaded !")
    print("Hello World !")
end

return plugin;