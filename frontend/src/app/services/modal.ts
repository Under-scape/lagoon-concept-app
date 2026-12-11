import { Service, signal } from "@angular/core";
import { Modal } from "../../type";

@Service()
export class ModalService {
    public title = signal("No Title");
    public modal = signal<Modal | null>(null);

    sendModal(title: string, modal: Modal) {

        this.modal.set(modal);
        this.title.set(title);
    }

    closeModal() {
        this.modal.set(null);
    }

    public test = "";
    displayRoomSettings() {
        this.sendModal("Room Settings", {
            submit_label: "Submit Settings",
            on_submit: () => { 
                this.closeModal();
            },
            compo: [
                {type: 'text', content: 'There are currently no settings.'}
            ]
        });
    }
}