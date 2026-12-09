---@type Plugin
local plugin = {
    name = "AdminApproval",
    author = "TheDreWen",
    version = "0.0.1",
    display_avatar = "icon.gif"
}

function plugin.on_client_connect(client)

    -- if client.is_admin then
        router:send_message(client.display_name .. ' has just joined to approve it: "!approve '.. client.id ..'"')
    -- end
end

return plugin