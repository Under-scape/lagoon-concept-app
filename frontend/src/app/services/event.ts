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
}
