/**
 * Contract of a plugin's client script (the file named by `client_script` in `plugin.lua`).
 * The module must `export const Plugin: Plugin`. It is loaded once per page, after the websocket opens,
 * from `/plugins/<name>/<client_script>`.
 */
export interface Plugin {
    /** Must equal the `name` of the Lua plugin: events are routed to the script by this value. */
    identifier: string;
    /** Called once, right after the module is loaded and `sendPluginEvent` is set. */
    onEnable?(): void;
    /** Called for each `Client:send_plugin_event` the server sends to this client for this plugin. */
    onPluginEvent?(content: any): void;
    /**
     * Sends an event to the Lua `on_plugin_event` hook of the same plugin. Injected by the host:
     * do not implement it. Throws if the websocket is not usable.
     */
    sendPluginEvent(content: any): void;
}
