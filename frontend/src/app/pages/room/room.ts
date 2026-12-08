import { Component, inject, OnDestroy, OnInit } from '@angular/core';
import { Api } from '../../services/api';
import { LagoonService } from '../../services/lagoon';
import { VideoService } from '../../services/video';
import { AudioService } from '../../services/audio';
import { EventService } from '../../services/event';
import { ConnectComponent } from '../../components/room/connect-component/connect-component';
import { ChatService } from '../../services/chat';
import { ViewComponent as DesktopViewComponent} from '../../components/room/desktop/view-component/view-component';
import { ViewComponent as MobileViewComponent} from '../../components/room/mobile/view-component/view-component';

@Component({
    imports: [ConnectComponent, DesktopViewComponent, MobileViewComponent],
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

