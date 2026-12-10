/** @type {import('../../type').Plugin} */
export const Plugin = {
    identifier: "debugScripting",
    onEnable() {
        console.log('DebugScripting Enable !');

        this.sendModal("Bienvenue", {});
    },
    onPluginEvent(content) {
        console.log(`DebugScripting : ${JSON.stringify(content)}`);
    }
};