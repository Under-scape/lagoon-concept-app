import { Component, inject, signal } from '@angular/core';
import { AudioService } from '../../../../services/audio';
import { LagoonService } from '../../../../services/lagoon';
import { EventService } from '../../../../services/event';
import { ChatService } from '../../../../services/chat';
import { Api } from '../../../../services/api';
import { ModalService } from '../../../../services/modal';
import { ScrollOnOverflow } from '../../../../directives/scroll-on-overflow';

@Component({
    imports: [ScrollOnOverflow],
    selector: 'mobile-view-component',
    styleUrl: './view-component.scss',
    templateUrl: './view-component.html',
    host: {
        '(touchstart)': 'onTouchStart($event)',
        '(touchend)': 'onTouchEnd($event)',
    },
})
export class ViewComponent {
    public audioService = inject(AudioService);
    public lagoonService = inject(LagoonService);
    public eventService = inject(EventService);
    public chatService = inject(ChatService);
    public modalService = inject(ModalService);
    public api = inject(Api);

    public copied = signal(false);

    public section = signal(1);

    private static readonly MAX_SECTION = 2;
    private static readonly SWIPE_MIN_DISTANCE = 50;
    private touchStartX = 0;
    private touchStartY = 0;

    public onTouchStart(event: TouchEvent) {
        this.touchStartX = event.changedTouches[0].clientX;
        this.touchStartY = event.changedTouches[0].clientY;
    }

    public onTouchEnd(event: TouchEvent) {
        const dx = event.changedTouches[0].clientX - this.touchStartX;
        const dy = event.changedTouches[0].clientY - this.touchStartY;

        if (Math.abs(dx) < ViewComponent.SWIPE_MIN_DISTANCE || Math.abs(dx) < Math.abs(dy)) return;

        if (dx < 0) {
            this.section.update(s => Math.min(ViewComponent.MAX_SECTION, s + 1));
        } else {
            this.section.update(s => Math.max(0, s - 1));
        }
    }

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
            this.lagoonService.send('message', { content: this.messageInput() });
            this.messageInput.set('');
        }
    }
}
