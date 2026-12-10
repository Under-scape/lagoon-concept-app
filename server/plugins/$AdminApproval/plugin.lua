---@type Plugin
local plugin = {
    name = "AdminApproval",
    author = "TheDreWen",
    version = "0.0.1",
    display_avatar = "icon.gif"
}

function plugin.on_client_connect(client)
    if not client.is_admin then
        client:set_force_muted(true);
        router:send_message(client.display_name .. ' has just joined to approve it: "!accept '.. client.uuid ..'"')
    end
end

function plugin.on_message(message)
    local client = router:get_clients()[message.author_uuid]
    if message.author_is_admin and string.sub(message.content, 0, 8) == '!accept ' then
        local user = router:get_clients()[string.sub(message.content, 9)]
        if user and user.is_force_muted then
            user:set_force_muted(false)
            router:send_message(user.id .. " approved !")
            return true
        else
            client:send_message("Client not found ! https://internal/plugins/AdminApproval/icon.gif")
            return true
        end
    elseif message.author_is_admin and string.sub(message.content, 0, 8) == '!refuse ' then
        local user = router:get_clients()[string.sub(message.content, 9)]
        if user and user.is_force_muted then
            user:disconnect()
            router:send_message(user.id .. " refused !")
            return true
        else
            client:send_message("Client not found !")
            return true
        end
    end

    return false
end

return plugin