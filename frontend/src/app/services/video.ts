import { Service, signal } from '@angular/core';

@Service()
export class VideoService {

    public canStream = signal<boolean>(true);

    async screen_share(): Promise<MediaStream | null> {
        try {
            const stream = await navigator.mediaDevices.getDisplayMedia({
                video: {width: 1920, height: 1080, frameRate: {ideal: 60}},
            });
            this.canStream.set(true);
            return stream;
        } catch (error) {
            this.canStream.set(false);
            return null;
        }
    }

    async createStream(track: MediaStreamTrack) {
        const stream = new MediaStream();
        stream.addTrack(track);
        return stream;
    }
}