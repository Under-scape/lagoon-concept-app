import { Component, inject, OnDestroy, OnInit, signal } from '@angular/core';
import { Api, Room as APIRoom } from '../../services/api';
import { LagoonService } from '../../services/lagoon';
import { VideoService } from '../../services/video';
import { AudioService } from '../../services/audio';
import { EventService } from '../../services/event';
import { ConnectComponent } from '../../components/room/connect-component/connect-component';
import { ChatService } from '../../services/chat';

@Component({
    imports: [ConnectComponent],
    providers: [],
    selector: 'app-room',
    styleUrl: './room.scss',
    templateUrl: './room.html',
})
export class Room implements OnInit, OnDestroy {
    public readonly api = inject(Api);
    public readonly lagoonService = inject(LagoonService);
    public readonly videoService = inject(VideoService);
    public readonly audioService = inject(AudioService);
    public readonly eventService = inject(EventService);
    public readonly chatService = inject(ChatService);

    ngOnInit(): void {
        this.eventService.load();
        // @ts-expect-error
        window.send = (v: string) => this.lagoonService.sendMessage(v);
    }

    ngOnDestroy(): void {
        this.eventService.unload();
    }

    public async disconnect() {
        await this.lagoonService.disconnect();
    }
    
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

