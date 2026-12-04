import { Component, inject, OnDestroy, OnInit, signal } from '@angular/core';
import { Api, Room as APIRoom } from '../../services/api';
import { LagoonService } from '../../services/lagoon';
import { VideoService } from '../../services/video';
import { AudioService } from '../../services/audio';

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
    private interval: number = 0;

    private resizeHandler = () => this.lagoonService.refreshSvg(!this.lagoonService.has_screen_share());


    private playSoundCtx: AudioContext | null = null;

    private readonly playSoundParams = {
        masterVolume: 26,
        bodyVolume: 36,
        limiter: true,
        pitchRise: 1,
        brass: 0.78,
        click: 0.22,
        durationMs: 90,
        fadeInPct: 4,
        fadeOutPct: 34,
        clickVolume: 2,
        clickTone: 2400,
        clickHardness: 31,
    };


    ngOnInit(): void {
        this.interval = setInterval(async () => {
            if (this.lagoonService.disconnected()) {
                this.api.room.set((await this.api.get_room()).data);
            }
        }, 1000);

        window.addEventListener('resize', this.resizeHandler);
    }

    ngOnDestroy(): void {
        window.removeEventListener('resize', this.resizeHandler);
        clearInterval(this.interval);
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
} 
