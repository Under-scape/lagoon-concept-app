import { Service, signal } from "@angular/core";

interface DateEvent {
    start: { day: number; month: number };
    end: { day: number; month: number };
    className: string;
}

@Service()
export class EventService {

    public windowWidth = signal(window.innerWidth);
    public windowHeight = signal(window.innerHeight);
    private resizeEventHandler = () => this.resizeEvent();
    private resizeEvent() {
        this.windowWidth.set(window.innerWidth);
        this.windowHeight.set(window.innerHeight);

        if (this.windowWidth() >= 1000) {
            this.flakeCount = 120;
        } else {
            this.flakeCount = 60;
        }
    }

    private static EVENTS: DateEvent[] = [
        {
            start: { day: 1, month: 12 },
            end: { day: 30, month: 12 },
            className: 'chrismas-event'
        }
    ];

    load() {
        window.addEventListener('resize', this.resizeEventHandler);
        if (this.getClass() == 'chrismas-event') {
            this.loadFlakeEvent();
        }
    }

    unload() {
        window.removeEventListener('resize', this.resizeEventHandler);
    }

    getYear(): number {
        return (new Date()).getFullYear();
    }

    getClass(date: Date = new Date()): string {


        const day = date.getDate();
        const month = date.getMonth() + 1;

        const event = EventService.EVENTS.find(event => {
            const current = month * 100 + day;
            const start = event.start.month * 100 + event.start.day;
            const end = event.end.month * 100 + event.end.day;

            return current >= start && current <= end;
        });

        return event?.className ?? 'none-event';
    }


    // Christmass
    public flakeEventRunning = signal(false);
    private flakeCount = 120;
    private flakes: any[] = [];
    private static FLAKE_SVG = `<svg width="22" height="22" viewBox="0 0 22 22" fill="none" xmlns="http://www.w3.org/2000/svg">
        <path d="M1 11H21M11 1V21M19 15L15 11L19 7M3 7L7 11L3 15M15 3L11 7L7 3M7 19L11 15L15 19"
            stroke-width="2" stroke-linecap="round" stroke-linejoin="round" stroke="#F3F4FF" />
    </svg>`;
    private static ROUND_SVG = `
        <svg
    width="5"
    height="5"
    viewBox="0 0 5 5"
    fill="none"
    xmlns="http://www.w3.org/2000/svg"
    >
    <path
        d="M5 2.5C5 3.88071 3.88071 5 2.5 5C1.11929 5 0 3.88071 0 2.5C0 1.11929 1.11929 0 2.5 0C3.88071 0 5 1.11929 5 2.5Z"
        fill="white"
    />
    </svg>
    `
    private flakeImage = new Image();
    private roundImage = new Image();
    
    private createFlake(type: 'round' | 'flake', randomY = true) {
        return {
            type,
            x: Math.random() * this.windowWidth(),
            y: randomY ? Math.random() * this.windowHeight() : -10,
            radius: type == 'flake' ? Math.random() * 3.5 + 1 : Math.random() * 1.5 + 1,
            speedY: Math.random() * 1.5 + 0.6,
            drift: Math.random() * 0.8 - 0.4,
            angle: Math.random() * Math.PI * 2,
            swing: Math.random() * 0.02 + 0.005,
            opacity : type == 'flake' ? Math.random() * 0.6 + 0.4 : Math.random() * 0.4 + 0.0,
        };
    }

    private loadFlakeEvent() {

        if (this.windowWidth() < 1000) {
            this.flakeCount = 60;
        }
        this.flakeImage.src = `data:image/svg+xml;charset=utf-8,${encodeURIComponent(EventService.FLAKE_SVG)}`;
        this.roundImage.src = `data:image/svg+xml;charset=utf-8,${encodeURIComponent(EventService.ROUND_SVG)}`;
        for (let i = 0; i < this.flakeCount; i++) {
            this.flakes.push(this.createFlake(Math.floor(Math.random() * 2) + 1 == 1 ? 'round' : 'flake', true));
        }

        this.updateFlakeEvent();
    }

    updateFlakeEvent() {
        const canvas = document.getElementById("snowCanvas") as HTMLCanvasElement | null;
        const ctx = canvas?.getContext("2d");

        if (canvas && ctx) {
            canvas.width = this.windowWidth();
            canvas.height = this.windowHeight();

            ctx.clearRect(0, 0, this.windowWidth(), this.windowHeight());

            for (let i = 0; i < this.flakes.length; i++) {
                const f = this.flakes[i];
                f.angle += f.swing;
                f.y += f.speedY;
                f.x += Math.sin(f.angle) * 0.6 + f.drift;

                if (f.y > this.windowHeight() + f.radius) {
                    this.flakes[i] = this.createFlake(Math.floor(Math.random() * 2) + 1 == 1 ? 'round' : 'flake', false);
                }

                if (f.x > this.windowWidth() + f.radius) {
                    f.x = -f.radius;
                } else if (f.x < -f.radius) {
                    f.x = this.windowWidth() + f.radius;
                }

                const size = f.radius * 6;
                ctx.save();
                ctx.globalAlpha = f.opacity;
                ctx.translate(f.x, f.y);
                ctx.rotate(f.angle);
                ctx.drawImage(f.type == 'flake' ? this.flakeImage : this.roundImage, -size / 2, -size / 2, size, size);
                ctx.restore();
            }
        }
        requestAnimationFrame(() => this.updateFlakeEvent());
    }
}
