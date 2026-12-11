/** @type {import('../../type').Plugin} */
export const Plugin = {
    identifier: "debugScripting",
    onEnable() {
        console.log('DebugScripting Enable !');

        this.sendModal("Bienvenue", {compo: [{type: 'text', content: '**Hello** *How Are You ?* __test__'}]});
    },
    onPluginEvent(content) {
        console.log(`DebugScripting : ${JSON.stringify(content)}`);
    }
};