import { Component, inject, OnDestroy, OnInit } from '@angular/core';
import { Api } from '../../../services/api';
import { LagoonService } from '../../../services/lagoon';

@Component({
    imports: [],
    selector: 'app-connect-component',
    styleUrl: './connect-component.scss',
    templateUrl: './connect-component.html',
})
export class ConnectComponent implements OnInit, OnDestroy {

    public readonly api = inject(Api);
    public readonly lagoonService = inject(LagoonService);
    private interval: number = 0;

    public async connect() {
        this.lagoonService.disconnected.set(!await this.lagoonService.init());
    }

    ngOnInit(): void {
        this.interval = setInterval(async () => {
            if (this.lagoonService.disconnected()) {
                this.api.room.set((await this.api.get_room()).data);
            }
        }, 1000);
    }

    ngOnDestroy(): void {
        clearInterval(this.interval);
    }
}
