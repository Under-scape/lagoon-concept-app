import { Service, signal } from '@angular/core';
import * as Tone from 'tone';

@Service()
export class AudioService {

    private streams: Map<string, MediaStream> = new Map();
    private audios: Map<string, HTMLAudioElement> = new Map();
    private gains: Map<string, GainNode> = new Map();

    public audioContext!: AudioContext;

    public microphones = signal<MediaDeviceInfo[]>([]);
    public ouputAudios = signal<MediaDeviceInfo[]>([]);

    public currentMicrophone = signal<string>("");
    public currentOuputAudio = signal<string>("");

    public hasMicroPermission = signal<boolean>(false);
    public cannotSelectSkinId = signal<boolean>(false);

    private readonly deviceEvent = () => this.loadDevices();

    public contextStreamDestination!: MediaStreamAudioDestinationNode;
    private contextAudio!: HTMLAudioElement;

    async load() {
        if (!this.audioContext || this.audioContext.state === 'closed') {
            this.audioContext = new AudioContext();
        }
        this.contextStreamDestination = this.audioContext.createMediaStreamDestination();
        this.contextAudio = new Audio();
        this.contextAudio.srcObject = this.contextStreamDestination.stream;
        await this.contextAudio.play().catch(() => { });
        await this.loadDevices();

        if (!this.cannotSelectSkinId()) {
            await this.contextAudio.setSinkId(this.currentOuputAudio());
        }

        navigator.mediaDevices.addEventListener('devicechange', this.deviceEvent);
    }

    async unload() {
        if (this.contextAudio) {
            this.contextAudio.pause();
            this.contextAudio.srcObject = null;
        }
        this.audioContext?.close();
        navigator.mediaDevices.removeEventListener('devicechange', this.deviceEvent);
    }


    // Private

    private async loadDevices() {
        if (await this.checkMicroPermission()) {
            this.hasMicroPermission.set(true);
        }

        const devices = await navigator.mediaDevices.enumerateDevices();
        const micros = devices.filter((d) => d.kind == 'audioinput');
        const outputs = devices.filter((d) => d.kind == 'audiooutput');

        if (!micros.some((d) => d.deviceId === this.currentMicrophone())) {
            this.currentMicrophone.set(micros.find((v) => v.deviceId == 'default')?.deviceId ?? micros[0]?.deviceId ?? "");
        }
        this.microphones.set(micros);

        let outputLost = !outputs.some((d) => d.deviceId === this.currentOuputAudio());
        if (outputLost) {
            this.currentOuputAudio.set(outputs.find((v) => v.deviceId == 'default')?.deviceId ?? outputs[0]?.deviceId ?? "");
        }
        this.ouputAudios.set(outputs);

        const audio = new Audio();
        this.cannotSelectSkinId.set(!(typeof audio.setSinkId === 'function'));

        if (outputLost) {
            this.setSpeaker(this.currentOuputAudio());
        }
    }

    private async checkMicroPermission() {
        try {
            const stream = await navigator.mediaDevices.getUserMedia({ audio: true });
            stream.getTracks().forEach((track) => track.stop());
            return true;
        } catch (error) {
            return false;
        }
    }

    // Public

    public setSpeaker(v: string) {
        this.currentOuputAudio.set(v);
        if (!this.cannotSelectSkinId()) {
            this.contextAudio.setSinkId(v);
        }
    }

    async getMicrophoneStream() {
        return await navigator.mediaDevices.getUserMedia({ audio: { deviceId: { exact: this.currentMicrophone() } } });
    }

    async setMicrophone(deviceId: string) {
        this.currentMicrophone.set(deviceId);
    }

    async closeAll(id: string) {
        this.closeMediaStream(id);
        this.closeGain(id);
        this.closeAudio(id);
    }

    // MediaStreams
    createStream(track: MediaStreamTrack, id: string | null = null) {
        const stream = new MediaStream();
        stream.addTrack(track);

        if (id) {
            this.registerMediaStream(id, stream);
        }

        return stream;
    }

    getMediaStream(id: string): MediaStream | undefined {
        return this.streams.get(id);
    }

    registerMediaStream(id: string, stream: MediaStream): void {
        this.streams.set(id, stream);
    }

    closeMediaStream(id: string): void {
        const stream = this.getMediaStream(id);
        if (stream) {
            this.streams.delete(id);
            for (let t of stream.getTracks()) {
                t.stop();
            }
        }
    }

    // Audio
    async createAudioFromStream(stream: MediaStream, id: string | null = null) {
        const audio = new Audio();
        audio.srcObject = stream;
        if (!this.cannotSelectSkinId()) {
            audio.setSinkId(this.currentOuputAudio());
        }

        if (id) {
            this.registerAudio(id, audio);
        }

        return audio;
    }
    async createAudioFromUrl(url: string, id: string | null = null) {
        const audio = new Audio(url);
        if (!this.cannotSelectSkinId()) {
            audio.setSinkId(this.currentOuputAudio());
        }
        return audio;
    }

    getAudio(id: string): HTMLAudioElement | undefined {
        return this.audios.get(id);
    }

    registerAudio(id: string, audio: HTMLAudioElement): void {
        this.audios.set(id, audio);
    }

    closeAudio(id: string): void {
        const audio = this.getAudio(id);
        if (audio) {
            audio.pause();
            audio.srcObject = null;

            this.audios.delete(id);
        }
    }

    // Gain
    createGain(id: string | null = null): GainNode {
        const gain = this.audioContext.createGain();
        gain.gain.value = 1;

        if (id) {
            this.registerGain(id, gain);
        }

        return gain;
    }

    setGainTarget(id: string, volume: number) {
        const now = this.audioContext.currentTime;
        const gain = this.getGain(id);
        if (gain) {
            gain.gain.setTargetAtTime(volume / 100, now, 0.1);
        }
    }

    registerGain(id: string, gain: GainNode): void {
        this.gains.set(id, gain);
    }

    getGain(id: string): undefined | GainNode {
        return this.gains.get(id);
    }

    closeGain(id: string): void {
        const gain = this.getGain(id);
        if (gain) {
            gain.disconnect();
            this.gains.delete(id);
        }
    }

    // Trust me, its not claude ;) ;) fr
    async playSoundHz(hz: number, mainVolume = 0.04) {
        await Tone.start();
        const now = Tone.immediate();
        const clickHz = Math.max(hz * 2.2, 1320);
        const clickVolume = 0.015;

        const gain = new Tone.Gain(0).toDestination();
        const filter = new Tone.Filter(hz * 1.5, 'lowpass').connect(gain);
        const oscillator = new Tone.Oscillator(hz, 'sawtooth').connect(filter);

        const clickGain = new Tone.Gain(0).toDestination();
        const click = new Tone.Oscillator(clickHz, 'triangle').connect(clickGain);

        gain.gain.setValueAtTime(0, now);
        gain.gain.linearRampToValueAtTime(mainVolume, now + 0.004);
        gain.gain.setValueAtTime(mainVolume, now + 0.06);
        gain.gain.exponentialRampToValueAtTime(0.0001, now + 0.09);

        oscillator.frequency.setValueAtTime(hz, now);
        oscillator.frequency.exponentialRampToValueAtTime(hz * 3.8, now + 0.09);

        filter.frequency.setValueAtTime(hz * 1.5, now);
        filter.frequency.linearRampToValueAtTime(hz * 5.5, now + 0.036);
        filter.frequency.exponentialRampToValueAtTime(hz * 7.6, now + 0.09);

        clickGain.gain.setValueAtTime(clickVolume, now);
        clickGain.gain.exponentialRampToValueAtTime(0.0001, now + 0.06);
        click.frequency.setValueAtTime(clickHz, now);
        click.frequency.exponentialRampToValueAtTime(Math.max(90, clickHz * 0.25), now + 0.055);

        oscillator.start(now).stop(now + 0.11);
        click.start(now).stop(now + 0.065);

        setTimeout(() => {
            oscillator.dispose();
            click.dispose();
            filter.dispose();
            gain.dispose();
            clickGain.dispose();
        }, 200);
    }
}