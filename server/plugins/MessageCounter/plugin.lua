---@type Plugin
local plugin = {
    name = "MessageCounter",
    version = "0.0.1",
    author = "TheDreWen",
    description = "Counts the messages sent by each person."
}

function plugin.on_enable()
    print("Plugin loaded!")
end

function plugin.on_message(message)

    if string.sub(message.content, 0, 6) == '!count' then
        local count_table = store:load(message.author_id)
        local count = 0
        if count_table then
            count = count_table['value']
        end
        router:get_clients()[message.author_uuid]:send_message(message.author_name .. ", you've sent ".. count .. " message(s).")
        return true
    end

    local count_table = store:load(message.author_id)
    local count = 1
    if count_table then
        count = count_table['value'] + 1
    end
    store:save(message.author_id, {
        value = count 
    })

    return false
end

return plugin