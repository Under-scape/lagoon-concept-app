---@type Plugin
local plugin = {
    name = "HelloWorld",
    version = "0.0.1",
    author = "TheDreWen",
}

---@type User[]
local total_clients = {}

function plugin.on_enable() 
    print("Plugin loaded !")
end

function plugin.on_client_connect(client)
    table.insert(total_clients, client)
    
    for _, u in ipairs(total_clients) do 
        print("User : " .. u.display_name)
    end
end

return plugin;