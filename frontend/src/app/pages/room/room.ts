import { Component, inject, signal } from '@angular/core';
import { Api } from '../../services/api';
import { LagoonService } from '../../services/lagoon';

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

    public async connect() {
        await this.lagoonService.init();
        this.connectedToRoom.set(true);
    }

    public async disconnect() {
        await this.lagoonService.disconnect();
        this.connectedToRoom.set(false);
    }
}
