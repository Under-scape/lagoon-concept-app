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
    /**
     * Displays a modal to the user of this client. Injected by the host: do not implement it.
     * Replaces the modal currently displayed, if any.
     */
    sendModal(title: string, modal: Modal): void;
    /** Closes the modal currently displayed, if any. Injected by the host: do not implement it. */
    closeModal(): void;
}

// Modal

/** A clickable button. */
export type ModalButton = {
    /** Discriminator of the element kind. */
    type: 'button';
    /** Text displayed on the button. */
    title: string;
    /** Called when the button is clicked. */
    on_click?: (event: Event) => void;
};

/** Event passed to input callbacks: `target` is the input element, so `event.target.value` is typed. */
export type ModalInputEvent = Event & { target: HTMLInputElement };

/** A text field. */
export type ModalInput = {
    /** Discriminator of the element kind. */
    type: 'input';
    /** Label displayed next to the field. */
    label?: string;
    /** HTML input type. Defaults to `'text'`. */
    input_type?: 'text' | 'password' | 'email';
    placeholder?: string;
    /** Initial value of the field. */
    value?: string;
    /** Called each time the value changes; read it with `event.target.value`. */
    on_change?: (event: ModalInputEvent) => void;
};

/** Buttons displayed side by side on a single row. */
export type ModalButtonSection = {
    /** Discriminator of the element kind. */
    type: 'button_section';
    /** Buttons of the row. */
    content: ModalButton[];
};

/** A plain text paragraph. */
export type ModalText = {
    /** Discriminator of the element kind. */
    type: 'text';
    /** Text of the paragraph. */
    content: string;
};

/** Content of a modal, passed to `Plugin.sendModal`. */
export type Modal = {
    /** Called when the user submits the modal. */
    on_submit?: () => void;
    /** Text of the submit button. Defaults to a translated "Submit". */
    submit_label?: string;
    /** Elements displayed from top to bottom: a button, an input, a row of buttons or a text paragraph. */
    compo: (ModalButton | ModalInput | ModalButtonSection | ModalText)[];
};
