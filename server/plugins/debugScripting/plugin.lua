---@type Plugin
local plugin = {
    name = "debugScripting",
    version = "0.0.1",
    author = "TheDreWen",
    client_script = "index.js"
}

function plugin.on_enable()
    print("Plugin loaded!")
end

function plugin.on_client_connect(client)
    for uuid, c in pairs(router:get_clients()) do
        c:send_plugin_event({type = 'connect', name = client.display_name})
    end
end

function plugin.on_plugin_event(content)
    print(content)
end

return plugin