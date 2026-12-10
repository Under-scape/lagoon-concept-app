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

function plugin.on_client_connect(client)
    client:set_force_muted(true)
    client:disconnect()
end

return plugin