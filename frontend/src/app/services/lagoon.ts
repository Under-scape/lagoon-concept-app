import { inject, isDevMode, Service, Signal, signal } from '@angular/core';
import { v4 as uuidv4 } from 'uuid';
import { Device } from 'mediasoup-client';
import { Consumer, MediaKind, Producer, RtpCapabilities, RtpParameters, Transport } from 'mediasoup-client/types';
import NoSleep from 'nosleep.js';
import { AudioService } from './audio';
import { ErrorService } from './error';
import { CookieService } from 'ngx-cookie-service';
import { Api, ClientState } from './api';
import hark from "hark";
import { VideoService } from './video';
import { ChatService } from './chat';
import { PluginService } from './plugin';

type Client = {
    uuid: string,
    display_name: string,
    avatar: string,
    muted: boolean,
    deafened: boolean,
    is_force_muted: boolean,
    is_force_deafened: boolean,
    is_admin: boolean,
    volume: number,
    producer_id?: string,
    consumer?: Consumer,
    hark_instance?: hark.Harker,
    speak: boolean,
    screen_shared: boolean
};

type ScreenShare = {
    client_uuid: string,
    uuid: string,
    producer?: Producer,
    consumer?: Consumer,
    stream: MediaStream
}

@Service()
export class LagoonService {
    // Injects
    private readonly errorService = inject(ErrorService);
    private readonly audioService = inject(AudioService);
    private readonly cookieService = inject(CookieService);
    private readonly videoService = inject(VideoService);
    private readonly chatService = inject(ChatService);
    private readonly pluginEvent = inject(PluginService);
    private readonly api = inject(Api);

    // Internal
    public isMuted = signal(false);
    public isForceMuted = signal(false);
    public isForceDeafened = signal(false);
    public isDeafened = signal(false);
    public isSpeak = signal(false);
    public uuid = '';
    private hark_instance?: hark.Harker;

    private ws!: WebSocket;

    private device!: Device;
    private routerRtpCapabilities!: RtpCapabilities;
    private producer_transport?: Transport;
    private producer?: Producer;
    private consumers_transport?: Transport;

    // ScreenShare
    public hasScreenShare = signal(false);
    public selfScreenShare = signal(false);
    public isFullScreen = signal(false);
    public screenShares = signal<Map<string, ScreenShare>>(new Map());
    public currentScreenShare = signal<string>("");

    private pingInterval: any = null;
    public clients = signal<Map<string, Client>>(new Map());

    private promises_ws: { uuid: string, res: any, rej: any }[] = [];

    private noSleep: NoSleep = new NoSleep();

    public disconnected = signal(true);

    async init(): Promise<boolean> {

        await this.audioService.load();

        return await new Promise((res) => {
            document.body.style.animation = 'backgroundAnimationSpeed 1s linear infinite';

            this.ws = new WebSocket(isDevMode() ? 'ws://localhost:3030/ws' : '/ws');

            this.ws.onopen = async () => {
                const auth = await this.sendAndReceive('auth', { jwt: this.cookieService.get('jwt') });

                if (!auth?.success) {
                    res(false);
                    return;
                }
                this.uuid = auth.uuid;

                this.device = new Device();
                this.sendAndReceive('rtp_capabilities', {}).then((r: any) => this.initMediasoup(r));
                this.pingInterval = setInterval(() => {
                    this.send('ping', {});
                }, 20000);

                
                await this.pluginEvent.init(this.ws);
                res(true);
            }

            this.ws.onclose = async () => {
                await this.disconnect();
                res(false);
            }

            this.ws.onmessage = async (message) => {
                const data = JSON.parse(message.data);

                if (data.kind == 'error') {
                    this.errorService.setError(data.data.details);
                }

                let promise = this.promises_ws.find((v) => v.uuid == data.transaction_uuid);

                if (promise) {
                    promise.res(data.data);
                    this.promises_ws = this.promises_ws.filter((v) => v.uuid != data.transaction_uuid);
                    return;
                }

                if (data.kind == 'add_client') {
                    if (this.consumers_transport && data.data.client.uuid != this.uuid && !this.clients().has(data.data.client.uuid) && this.uuid != '') {
                        this.audioService.playSoundHz(200, 0.5);
                        this.addClient(data.data.client);
                    }
                } else if (data.kind == 'remove_client') {
                    const clients = this.clients();
                    const client = clients.get(data.data.uuid);
                    if (client) {
                        if (client.screen_shared) {
                            this.closeScreenShare(this.currentScreenShare());
                        }
                        client.consumer?.close();
                        this.audioService.closeAll(`lagoon-client-${client.uuid}`);
                        this.audioService.playSoundHz(80, 0.5);
                        clients.delete(data.data.uuid);
                    }
                    this.clients.set(new Map(clients));
                } else if (data.kind == 'screen_share') {
                    const { status, uuid, producer_id, client_uuid } = data.data;

                    if (status == 'START') {
                        await this.consume(client_uuid, producer_id, uuid);
                    } else if (status == 'STOP') {
                        this.closeScreenShare(uuid);
                    }

                } else if (data.kind == 'sync_client_state') {
                    const { uuid, is_force_muted, is_force_deafened, muted, deafened, producer_id } = data.data.client as ClientState;

                    if (uuid == this.uuid) {
                        this.isForceMuted.set(is_force_muted);
                        this.isForceDeafened.set(is_force_deafened);
                    } else {
                        const clients = this.clients();
                        const client = clients.get(uuid);
                        if (client && this.consumers_transport) {
                            client.deafened = deafened;
                            client.muted = muted;
                            client.is_force_muted = is_force_muted;
                            client.is_force_deafened = is_force_deafened;

                            if (!client.producer_id && producer_id) {
                                client.producer_id = producer_id;
                                this.consume(client.uuid, producer_id);
                            }
                            this.clients.set(new Map(clients))
                        }
                    }
                } else if (data.kind == 'message') {
                    this.chatService.addMessage(data.data);
                } else if (data.kind == 'plugin_event') {
                    this.pluginEvent.on_plugin_event(data.data.plugin, data.data.content);
                }
            }
        });
    }

    async send(kind: string, data: any) {
        try {
            let uuid = uuidv4()
            this.ws.send(JSON.stringify({ kind, data, transaction_uuid: uuid }));
        } catch (error) {
            await this.disconnect();
        }
    }

    async addClient(clientState: ClientState) {
        if (!this.clients().has(clientState.uuid)) {
            const client: Client = {
                volume: 100,
                producer_id: clientState.producer_id,
                display_name: clientState.display_name,
                avatar: clientState.avatar,
                deafened: clientState.deafened,
                is_force_deafened: clientState.is_force_deafened,
                is_force_muted: clientState.is_force_muted,
                muted: clientState.muted,
                uuid: clientState.uuid,
                is_admin: clientState.is_admin,
                speak: false,
                screen_shared: false
            };
            this.clients.update((cs) => {
                cs.set(clientState.uuid, client);
                return new Map(cs);
            });

            if (client.producer_id) {
                await this.consume(client.uuid, client.producer_id);
            }
        }
    }

    async consume(client_uuid: string, producer_id: string, screen_share_uuid?: string) {
        let value: { consumer_id: string, kind: MediaKind, rtp_parameters: RtpParameters } = await this.sendAndReceive('consume', { producer_id: producer_id, rtp_capabilities: this.device.recvRtpCapabilities });
        if (value && this.consumers_transport) {
            let { consumer_id, kind, rtp_parameters } = value;
            const consumer = await this.consumers_transport.consume({ id: consumer_id, producerId: producer_id, kind, rtpParameters: rtp_parameters });

            if (kind == 'audio') {
                if (this.isDeafened()) {
                    consumer.pause();
                } else {
                    consumer.resume();
                }

                const stream = this.audioService.createStream(consumer.track, `lagoon-client-${client_uuid}`);
                const audio = await this.audioService.createAudioFromStream(stream, `lagoon-client-${client_uuid}`);
                audio.muted = true;
                const gain = this.audioService.createGain(`lagoon-client-${client_uuid}`);

                let source = this.audioService.audioContext.createMediaStreamSource(stream);
                source.connect(gain)
                gain.connect(this.audioService.contextStreamDestination);

                let hark_instance = hark(stream, {});
                hark_instance.on('speaking', () => {
                    const clients = this.clients();
                    const client = clients.get(client_uuid);
                    if (client) {
                        client.speak = true;
                        this.clients.set(new Map(clients))
                    }
                });
                hark_instance.on('stopped_speaking', () => {
                    const clients = this.clients();
                    const client = clients.get(client_uuid);
                    if (client) {
                        client.speak = false;
                        this.clients.set(new Map(clients))
                    }
                });

                audio.play().catch(() => { }); // For Chrome Bug

                this.clients.update((m) => {
                    let c = m.get(client_uuid);
                    if (c) {
                        c.consumer = consumer;
                        c.hark_instance = hark_instance;
                    } else {
                        consumer.close();
                        this.audioService.closeAll(`lagoon-client-${client_uuid}`);
                    }
                    return new Map(m);
                });
            } else {
                const screenShare: ScreenShare = {
                    client_uuid,
                    uuid: screen_share_uuid!,
                    consumer: consumer,
                    stream: await this.videoService.createStream(consumer.track)
                };
                this.screenShares.update((c) => {
                    c.set(screen_share_uuid!, screenShare);
                    return new Map(c);
                });
                this.currentScreenShare.set(screen_share_uuid!);
                this.clients.update((m) => {
                    let c = m.get(client_uuid);
                    if (c) {
                        c.screen_shared = true;
                    } else {
                        this.closeScreenShare(this.currentScreenShare());
                    }
                    return new Map(m);
                });
                this.hasScreenShare.set(true);
                this.selfScreenShare.set(false);
                this.refreshSvg();
            }
        }
    }

    async sendAndReceive(kind: string, data: any): Promise<any> {
        let uuid = uuidv4()
        try {
            this.ws.send(JSON.stringify({ kind, data, transaction_uuid: uuid }));
        } catch (error) {
            await this.disconnect();
            return null;
        }

        return new Promise((res, rej) => {
            this.promises_ws.push({ uuid, res, rej });
        });
    }

    async initMediasoup(r: any) {


        this.routerRtpCapabilities = r.rtp_capabilities;
        await this.device.load({ routerRtpCapabilities: this.routerRtpCapabilities });
        const result: any = await this.sendAndReceive('create_transport', { is_producer: true });

        this.sendAndReceive('create_transport', { is_producer: false }).then(async (result: any) => {
            const { id, dtls_parameters, ice_candidates, ice_parameters } = result;

            this.consumers_transport = this.device.createRecvTransport({ id, iceParameters: ice_parameters, dtlsParameters: dtls_parameters, iceCandidates: ice_candidates });
            this.consumers_transport.on('connect', async ({ dtlsParameters }, callback, errback) => {
                let result = await this.sendAndReceive('connect_transport', { is_producer: false, dtls_parameters: dtlsParameters });
                if (result) {
                    callback();
                } else {
                    errback(Error());
                }
            });
            const clients_data: any = await this.sendAndReceive('fetch_clients', {});
            clients_data?.clients?.forEach((c: any) => this.addClient(c));
        });


        const { id, dtls_parameters, ice_candidates, ice_parameters } = result;
        this.producer_transport = this.device.createSendTransport({ id, iceParameters: ice_parameters, dtlsParameters: dtls_parameters, iceCandidates: ice_candidates });

        this.producer_transport.on('connect', async ({ dtlsParameters }, callback, errback) => {
            let result = await this.sendAndReceive('connect_transport', { is_producer: true, dtls_parameters: dtlsParameters });
            if (result) {
                callback();
            } else {
                errback(Error());
            }
        });

        this.producer_transport.on('produce', async ({ kind, rtpParameters }, callback, errback) => {
            let result: any = await this.sendAndReceive('produce', { kind, rtp_parameters: rtpParameters });
            if (result) {
                callback(result.id);
            } else {
                errback(Error());
            }
        });
        await this.produce();
    }

    public async produce() {
        if (this.producer_transport) {
            try {
                const micro_stream = await this.audioService.getMicrophoneStream();
                this.audioService.registerMediaStream('lagoon-self-input', micro_stream);
                this.hark_instance = hark(micro_stream, {});
                this.hark_instance.on('speaking', () => {
                    this.isSpeak.set(true);
                });
                this.hark_instance.on('stopped_speaking', () => {
                    this.isSpeak.set(false);
                });

                const track = micro_stream.getTracks()[0];
                this.producer = await this.producer_transport.produce({ track });
                this.producer.resume();
                this.audioService.hasMicroPermission.set(true);
                this.mute(false);
            } catch (error) {
                this.audioService.hasMicroPermission.set(false);
                this.mute(true);
            }

            this.noSleep.enable();
        }
    }

    public async screenShare() {
        if (((!this.hasScreenShare() && !this.api.user().is_admin) || this.api.user().is_admin) && this.producer_transport) {
            const stream = await this.videoService.screen_share();
            const r = await this.sendAndReceive('screen_share', {status: 'START'});
            if (r.status == 'REJECT') {
                stream?.getTracks().forEach((t) => t.stop());
                return;
            }
            this.selfScreenShare.set(true);
            this.currentScreenShare.set(r.uuid);
            if (stream) {
                const vTrack = stream?.getVideoTracks()[0];
                const producer = await this.producer_transport.produce({ track: vTrack, encodings: [{ maxBitrate: 4_000_000 }] });
                vTrack.addEventListener('ended', () => this.stopScreenShare());
                producer.resume();
                this.screenShares.update((c) => {
                    c.set(r.uuid, {client_uuid: this.uuid, uuid: this.currentScreenShare(), stream: stream, producer});
                    return new Map(c);
                });
                this.hasScreenShare.set(true);
                this.refreshSvg();
            } else {
                this.closeScreenShare(this.currentScreenShare());
            }
        }
    }

    public toggleFullScreen() {
        this.isFullScreen.update((v) => !v);
    }

    public async stopScreenShare() {
        if (this.selfScreenShare()) {
            this.closeScreenShare(this.currentScreenShare());
        }
    }

    public async closeScreenShare(uuid: string) {
        if (this.selfScreenShare()) await this.sendAndReceive('screen_share', { status: 'STOP' });
        const sc = this.screenShares().get(uuid);
        sc?.producer?.close();
        sc?.consumer?.close();
        sc?.stream.getTracks().forEach((t) => t.stop());
        this.screenShares.update((c) => {
            c.delete(uuid);
            return new Map(c);
        });
        this.isFullScreen.set(false);
        this.hasScreenShare.set(false);
        this.selfScreenShare.set(false);
    }

    public async changeProducerTrack(track: MediaStreamTrack) {
        await this.producer?.replaceTrack({ track });
    }

    public async mute(value: boolean | null = null) {

        if (this.isForceMuted() || this.isForceDeafened() || this.isDeafened() || (!this.audioService.hasMicroPermission() && !value)) {
            return;
        }

        if (value == null) {
            value = !this.isMuted();
        }

        if (value) {
            this.producer?.pause();
        } else {
            this.producer?.resume();
        }

        this.send('sync_client_state', { is_muted: value, is_deafened: this.isDeafened(), want_stop_screen_share: false });
        this.isMuted.set(value);
    }

    public async deafen(value: boolean | null = null) {

        if (this.isForceDeafened()) {
            return;
        }

        if (value == null) {
            value = !this.isDeafened();
        }

        if (value) {
            this.clients().forEach((v) => v.consumer?.pause());
            this.isMuted.set(true);
            this.producer?.pause();
        } else {
            this.clients().forEach((v) => v.consumer?.resume());
        }
        this.send('sync_client_state', { is_muted: this.isMuted(), is_deafened: value, want_stop_screen_share: false });
        this.isDeafened.set(value);
    }

    public async changeClientVolume(uuid: string, value: string) {
        const clients = this.clients();
        const client = clients.get(uuid);
        if (client) {
            client.volume = parseInt(value);
            this.audioService.setGainTarget(`lagoon-client-${client.uuid}`, client.volume);
        }
        this.clients.set(new Map(clients));
    }



    clamp(v: number, min: number, max: number) {
        return Math.max(min, Math.min(max, v));
    }

    getAvatar(el: HTMLDivElement) {
        const r = el.getBoundingClientRect();
        return {
            left: { x: r.left, y: r.top + r.height / 2 },
            right: { x: r.right, y: r.top + r.height / 2 },
            cx: r.left + r.width / 2
        };
    }

    getScreen(cx: number, target: HTMLDivElement, spread: number) {
        const r = target.getBoundingClientRect();
        const h = spread / 2;

        return {
            left: {
                x: this.clamp(cx - h, r.left, r.right),
                y: r.bottom
            },
            right: {
                x: this.clamp(cx + h, r.left, r.right),
                y: r.bottom
            }
        };
    }

    public async refreshSvg() {
        const spread = 374;
        const poly = document.getElementById("poly") as SVGElement | null;
        const user = this.screenShares().get(this.currentScreenShare())?.client_uuid ?? this.uuid;
        const userIcon = document.getElementById("user-icon-" + user) as HTMLDivElement | null;
        const screen = document.getElementById("screen") as HTMLDivElement | null;
        if (poly && userIcon && screen) {
            const a = this.getAvatar(userIcon);
            const s = this.getScreen(a.cx, screen, spread);

            poly.setAttribute("points",
                `${a.left.x},${a.left.y}
                        ${a.right.x},${a.right.y}
                        ${s.right.x},${s.right.y}
                        ${s.left.x},${s.left.y}`
            );
        }

        if (this.hasScreenShare()) {
            requestAnimationFrame(() => this.refreshSvg());
        }
    }

    public async sendMessage(content: string) {
        this.send('message', {content});
    }

    public async disconnect() {
        if (this.disconnected()) {
            return;
        }
        this.disconnected.set(true);

        this.ws.close();
        document.body.style.animation = 'backgroundAnimation 20s linear infinite';
        if (this.pingInterval) {
            clearInterval(this.pingInterval);
        }
        this.promises_ws.forEach((v) => v.rej("disconnected"));
        this.promises_ws = [];
        [...this.clients().values()].forEach((c) => {
            try {
                c.consumer?.close();
            } catch (error) { }
            c.hark_instance?.stop();
            this.audioService.closeAll(`lagoon-client-${c.uuid}`);
        });
        [...this.screenShares().keys()].forEach((u) => this.closeScreenShare(u)); 
        this.hasScreenShare.set(false);
        this.selfScreenShare.set(false);
        this.isFullScreen.set(false);
        this.screenShares.set(new Map());
        this.hark_instance?.stop();
        this.clients.set(new Map());
        this.audioService.closeMediaStream('lagoon-self-input')
        try {
            this.producer?.close();
            this.producer_transport?.close();
            this.consumers_transport?.close();
        } catch (error) { }
        this.producer_transport = undefined;
        this.consumers_transport = undefined;
        this.producer = undefined;

        this.isMuted.set(false);
        this.isDeafened.set(false);
        this.isForceMuted.set(false);
        this.isForceDeafened.set(false);
        this.isFullScreen.set(false);

        this.noSleep.disable();
        this.audioService.unload();
    }
}
