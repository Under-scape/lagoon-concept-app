import { Component, inject, signal } from '@angular/core';
import { AudioService } from '../../../../services/audio';
import { LagoonService } from '../../../../services/lagoon';
import { EventService } from '../../../../services/event';
import { Api } from '../../../../services/api';
import { ChatService } from '../../../../services/chat';
import { ModalService } from '../../../../services/modal';
import { ScrollOnOverflow } from '../../../../directives/scroll-on-overflow';
import { ModalButton, ModalButtonSection, ModalInput } from '../../../../../type';

@Component({
    imports: [ScrollOnOverflow],
    selector: 'desktop-view-component',
    styleUrl: './view-component.scss',
    templateUrl: './view-component.html',
})
export class ViewComponent {
    public audioService = inject(AudioService);
    public lagoonService = inject(LagoonService);
    public eventService = inject(EventService);
    public chatService = inject(ChatService);
    public modalService = inject(ModalService);
    public api = inject(Api);

    public copied = signal(false);

    public copyLink() {
        const link = window.location.toString();
        navigator.clipboard.writeText(link);
        if (!this.copied()) {
            this.copied.set(true);
            setTimeout(() => this.copied.set(false), 300);
        }
    }

    public uuidToSingleNumber(uuid: string) {
        return Number(BigInt("0x" + uuid.replace(/-/g, "")) % 10n);
    }
    
    messageInput = signal("");
    public updateMessage(v: string) {
        this.messageInput.set(v);
    }
    public sendMessage() {
        if (this.messageInput().length > 0) {
            this.lagoonService.send('message', {content: this.messageInput()});
            this.messageInput.set('');
        }
    }
}
