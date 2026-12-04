import { Component, inject, OnDestroy, OnInit, signal } from '@angular/core';
import { Api, Room as APIRoom } from '../../services/api';
import { LagoonService } from '../../services/lagoon';
import { VideoService } from '../../services/video';

@Component({
    imports: [],
    selector: 'app-room',
    styleUrl: './room.scss',
    templateUrl: './room.html',
})
export class Room implements OnInit, OnDestroy {

    public connectedToRoom = signal(false);
    public readonly api = inject(Api);
    public readonly lagoonService = inject(LagoonService);
    public readonly videoService = inject(VideoService);
    private interval: number = 0;

    ngOnInit(): void {
        this.interval = setInterval(async () => {
            if (!this.connectedToRoom()) {
                this.api.room.set((await this.api.get_room()).data);
            }
        }, 1500);
    }

    ngOnDestroy(): void {
        clearInterval(this.interval);
    }

    public async connect() {
        await this.lagoonService.init();
        this.connectedToRoom.set(true);
    }

    public async disconnect() {
        await this.lagoonService.disconnect();
        this.connectedToRoom.set(false);
    }

    public async shareScreen() {
        await this.videoService.load();
    }

    public async stopShareScreen() {
        await this.videoService.unload();
    }
}
