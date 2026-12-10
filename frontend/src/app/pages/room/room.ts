import { Component, inject, OnDestroy, OnInit } from '@angular/core';
import { LagoonService } from '../../services/lagoon';
import { EventService } from '../../services/event';
import { ConnectComponent } from '../../components/room/connect-component/connect-component';
import { ViewComponent as DesktopViewComponent} from '../../components/room/desktop/view-component/view-component';
import { ViewComponent as MobileViewComponent} from '../../components/room/mobile/view-component/view-component';
import { Modal } from '../../components/room/modal/modal';

@Component({
    imports: [ConnectComponent, DesktopViewComponent, MobileViewComponent, Modal],
    providers: [],
    selector: 'app-room',
    styleUrl: './room.scss',
    templateUrl: './room.html',
})
export class Room implements OnInit, OnDestroy {
    public readonly eventService = inject(EventService);
    public readonly lagoonService = inject(LagoonService);

    ngOnInit(): void {
        this.eventService.load();
    }

    ngOnDestroy(): void {
        this.eventService.unload();
    }
}

