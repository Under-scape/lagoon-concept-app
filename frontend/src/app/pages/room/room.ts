import { Component, inject, signal } from '@angular/core';
import { Api } from '../../services/api';

@Component({
    imports: [],
    selector: 'app-room',
    styleUrl: './room.scss',
    templateUrl: './room.html',
})
export class Room {

    public connectedToRoom = signal(false);
    public readonly api = inject(Api);

    public async connect() {

        this.connectedToRoom.set(true);
    }

    public async disconnect() {

        this.connectedToRoom.set(false);
    }
}
