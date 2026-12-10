import { inject, isDevMode, Service } from "@angular/core";
import { v4 as uuidv4 } from 'uuid';
import { Api } from "./api";
import { Plugin } from "../../type";
import { ModalService } from "./modal";

@Service()
export class PluginService {
    private api = inject(Api);
    private modalService = inject(ModalService);

    private plugins: Plugin[] = [];

    async init(ws: WebSocket) {

        await Promise.all(this.api.room().plugins.filter((p) => p.client_script).map(async (p) => {
            // The version in the URL is a cache buster: a new plugin version is never served from a stale cached module.
            const url = (isDevMode() ? 'http://localhost:3030' : '') + `/plugins/${p.name}/${p.client_script}?v=${encodeURIComponent(p.version)}`;
            const plugin: { Plugin: Plugin } = await import(/* @vite-ignore */ url);
            plugin.Plugin.sendPluginEvent = (content) => {
                try {
                    let uuid = uuidv4()
                    ws.send(JSON.stringify({ kind: 'plugin_event', data: { plugin: p.name, content }, transaction_uuid: uuid }));
                } catch (error) {
                    throw new Error("Unable to send the event plugin.");
                }
            }
            plugin.Plugin.sendModal = (title, modal) => {
                this.modalService.sendModal(title, modal);
            }
            plugin.Plugin.closeModal = () => {
                this.modalService.closeModal();
            }

            if (plugin.Plugin.onEnable) {
                plugin.Plugin.onEnable();
            }
            this.plugins.push(plugin.Plugin);
        }));
    }
    
    on_plugin_event(plugin: string, content: any) {
        this.plugins.filter((p) => p.identifier == plugin && p.onPluginEvent).forEach((v) => {
            // @ts-expect-error
            v.onPluginEvent(content);
        })
    }
}