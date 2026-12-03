import { Component, inject, signal } from '@angular/core';
import { Api } from '../../services/api';
import { LagoonService } from '../../services/lagoon';
import { VideoService } from '../../services/video';

@Component({
    imports: [],
    selector: 'app-room',
    styleUrl: './room.scss',
    templateUrl: './room.html',
})
export class Room {

    public connectedToRoom = signal(false);
    public readonly api = inject(Api);
    public readonly lagoonService = inject(LagoonService);
    public readonly videoService = inject(VideoService);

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
