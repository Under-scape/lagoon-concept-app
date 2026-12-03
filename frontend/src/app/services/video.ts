import { Service, signal } from '@angular/core';

@Service()
export class VideoService {

    public stream!: MediaStream;
    public canStream = signal<boolean>(true);
    public loaded = signal<boolean>(false);

    async load() {
        try {
            this.stream = await navigator.mediaDevices.getDisplayMedia({
                video: true,
                audio: true
            });
            this.canStream.set(true);
            this.loaded.set(true);
        } catch (error) {
            this.canStream.set(false);
            this.unload();
        }
    }

    async unload() {
        this.loaded.set(false);
        this.stream?.getTracks().forEach((t) => t.stop());
    }
}