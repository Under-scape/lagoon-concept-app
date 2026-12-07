import { Component, inject, OnDestroy, OnInit, signal } from '@angular/core';
import { Api, Room as APIRoom } from '../../services/api';
import { LagoonService } from '../../services/lagoon';
import { VideoService } from '../../services/video';
import { AudioService } from '../../services/audio';
import { EventService } from '../../services/event';

@Component({
    imports: [],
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
    private interval: number = 0;

    ngOnInit(): void {
        this.interval = setInterval(async () => {
            if (this.lagoonService.disconnected()) {
                this.api.room.set((await this.api.get_room()).data);
            }
        }, 1000);

        this.eventService.load();

        // @ts-expect-error
        window.send = (v: string) => this.lagoonService.sendMessage(v);
    }

    ngOnDestroy(): void {
        clearInterval(this.interval);
        this.eventService.unload();
    }

    public async connect() {
        this.lagoonService.disconnected.set(!await this.lagoonService.init());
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
}

