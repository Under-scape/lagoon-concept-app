import { inject, isDevMode, Service, signal } from "@angular/core";
import { Api } from "./api";
import { AudioService } from "./audio";

type Message = {
    content: string;
    author_uuid: string;
    author_avatar: string;
    author_name: string;
    author_is_admin: boolean;
};

@Service()
export class ChatService {
    private readonly urlRegex = /https:\/\/[^\s<>"']+/gi;
    private readonly imageExt = /\.(jpe?g|png|gif|webp|avif|bmp)$/i;
    private apiService = inject(Api);
    private audioService = inject(AudioService);

    public messages = signal<Message[]>([]);

    public addMessage(data: Message) {
        this.messages.update((v) => {
            v.push(data);
            return [...v];
        });

        const div = document.querySelector(".div-flex-messages-scroll") as HTMLDivElement | undefined;
        if (div) {
            setTimeout(() => div.scrollTo({ top: div.scrollHeight, behavior: 'smooth' }), 100);
            this.audioService.playSoundHz(400, 0.1);
        }
    }

    toHtml(text: string): string {
        let html = '';
        let last = 0;

        for (const m of text.matchAll(this.urlRegex)) {
            const start = m.index!;
            const trailing = m[0].match(/[.,;:!?)\]]+$/)?.[0] ?? '';
            const url = m[0].slice(0, m[0].length - trailing.length);

            html += this.escape(text.slice(last, start));
            html += this.isLocalUrl(url) ? `<img  src="${url.replace('https://internal', (isDevMode() ? 'http://localhost:3030' : ''))}"  alt="" class="chat-img">`
                : this.isImageUrl(url)
                ? `<img  src="${this.apiService.api_url}/proxy?url=${encodeURIComponent(url)}"  alt="" class="chat-img">`
                : `<a href="${this.escape(url)}" target="_blank" rel="noopener noreferrer">${this.escape(url)}</a>`;
            html += this.escape(trailing);

            last = start + m[0].length;
        }
        html += this.escape(text.slice(last));

        return html.replace(/\r?\n/g, '<br>');
    }

    private isLocalUrl(raw: string): boolean {
        try {
            const u = new URL(raw);
            return u.protocol === 'https:' && u.hostname == 'internal';
        } catch (error) {
            return false;
        }
    }

    private isImageUrl(raw: string): boolean {
        try {
            const u = new URL(raw);
            return u.protocol === 'https:' && (this.imageExt.test(u.pathname) || [...u.searchParams.keys()].includes('format'));
        } catch {
            return false;
        }
    }

    private escape(s: string): string {
        return s
            .replace(/&/g, '&amp;')
            .replace(/</g, '&lt;')
            .replace(/>/g, '&gt;')
            .replace(/"/g, '&quot;')
            .replace(/'/g, '&#39;');
    }
}
