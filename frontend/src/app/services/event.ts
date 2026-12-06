import { Service } from "@angular/core";

interface DateEvent {
    start: { day: number; month: number };
    end: { day: number; month: number };
    className: string;
}

@Service()
export class EventService {

    private static EVENTS: DateEvent[] = [
        {
            start: { day: 1, month: 12 },
            end: { day: 30, month: 12 },
            className: 'chrismas-event'
        }
    ];

    load() {
        if (this.getClass() == 'chrismas-event') {
            this.loadFlakeEvent();
        }
    }

    unload() {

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
    private windowWidth = window.innerWidth;
    private windowHeight = window.innerHeight;
    private flakeCount = 120;
    private flakes: any[] = [];

    private createFlake(randomY = true) {
        return {
            x: Math.random() * this.windowWidth,
            y: randomY ? Math.random() * this.windowHeight : -10,
            radius: Math.random() * 3.5 + 1,
            speedY: Math.random() * 1.5 + 0.6,
            drift: Math.random() * 0.8 - 0.4,
            angle: Math.random() * Math.PI * 2,
            swing: Math.random() * 0.02 + 0.005,
            opacity: Math.random() * 0.6 + 0.4
        };
    }

    private loadFlakeEvent() {
        for (let i = 0; i < this.flakeCount; i++) {
            this.flakes.push(this.createFlake(true));
        }
    }

    updateFlakeEvent() {
        const canvas = document.getElementById("snowCanvas") as HTMLCanvasElement;
        const ctx = canvas.getContext("2d");

        if (canvas && ctx) {
            canvas.width = this.windowHeight;
            canvas.height = this.windowWidth;

            ctx.clearRect(0, 0, this.windowWidth, this.windowHeight);

              for (let i = 0; i < this.flakes.length; i++) {
                const f = this.flakes[i];
                f.angle += f.swing;
                f.y += f.speedY;
                f.x += Math.sin(f.angle) * 0.6 + f.drift;

                if (f.y > this.windowHeight + f.radius) {
                  this.flakes[i] = this.createFlake(false);
                }

                if (f.x > this.windowWidth + f.radius) {
                  f.x = -f.radius;
                } else if (f.x < -f.radius) {
                  f.x = this.windowWidth + f.radius;
                }

                ctx.beginPath();
                ctx.arc(f.x, f.y, f.radius, 0, Math.PI * 2);
                ctx.fillStyle = `rgba(255, 255, 255, ${f.opacity})`;
                ctx.fill();
              }

            requestAnimationFrame(() => this.updateFlakeEvent());
        }
    }
}

// window.addEventListener("resize", () => {
//   width = canvas.width = window.innerWidth;
//   height = canvas.height = window.innerHeight;
// });


// function createFlake(randomY = true) {
//   return {
//     x: Math.random() * width,
//     y: randomY ? Math.random() * height : -10,
//     radius: Math.random() * 3.5 + 1,
//     speedY: Math.random() * 1.5 + 0.6,
//     drift: Math.random() * 0.8 - 0.4,
//     angle: Math.random() * Math.PI * 2,
//     swing: Math.random() * 0.02 + 0.005,
//     opacity: Math.random() * 0.6 + 0.4
//   };
// }

// for (let i = 0; i < flakeCount; i++) {
//   flakes.push(createFlake(true));
// }

// function update() {
//   ctx.clearRect(0, 0, width, height);

//   for (let i = 0; i < flakes.length; i++) {
//     const f = flakes[i];
//     f.angle += f.swing;
//     f.y += f.speedY;
//     f.x += Math.sin(f.angle) * 0.6 + f.drift;

//     if (f.y > height + f.radius) {
//       flakes[i] = createFlake(false);
//     }

//     if (f.x > width + f.radius) {
//       f.x = -f.radius;
//     } else if (f.x < -f.radius) {
//       f.x = width + f.radius;
//     }

//     ctx.beginPath();
//     ctx.arc(f.x, f.y, f.radius, 0, Math.PI * 2);
//     ctx.fillStyle = `rgba(255, 255, 255, ${f.opacity})`;
//     ctx.fill();
//   }

//   requestAnimationFrame(update);
// }

// update();