---@type Plugin
local plugin = {
    name = "HelloWorld",
    version = "0.0.1",
    author = "TheDreWen",
}

function plugin.on_enable() 
    print("Plugin loaded !")
    print("Hello World !")

    print(store:load('helloworld'))
    store:save('hello', { "world" })
    print(store:load('hello'))
end

function plugin.on_client_connect(client)     
    router:send_message("Hello World, "..client.display_name.." !")
end

return plugin