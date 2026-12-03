use std::{
    collections::HashMap,
    num::{NonZeroU8, NonZeroU32},
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
};

use getset::Getters;
use mediasoup::{
    router::{Router, RouterOptions},
    types::rtp_parameters::{
        MimeTypeAudio, MimeTypeVideo, RtcpFeedback, RtpCapabilitiesFinalized, RtpCodecCapability,
        RtpCodecParametersParameters,
    },
    webrtc_transport::{WebRtcTransport, WebRtcTransportOptions},
    worker::Worker,
};
use tokio::sync::RwLock;
use uuid::Uuid;

use crate::{
    utils::{config::Config, logger}, ws::{
        client::Client, enums::{ClientState, WsResponse, WsResponseKind},
    },
};

#[derive(Clone, Getters, Debug)]
#[getset(get = "pub")]
pub struct LagoonRouter {
    router: Router,
    name: String,
    config: Config,
    client_count: Arc<AtomicUsize>,
    clients: Arc<RwLock<HashMap<String, Client>>>,
}

impl LagoonRouter {
    pub async fn new(worker: &Worker, config: &Config) -> Self {
        let audio_codec = RtpCodecCapability::Audio {
            mime_type: MimeTypeAudio::Opus,
            preferred_payload_type: None,
            clock_rate: NonZeroU32::new(48000).unwrap(),
            channels: NonZeroU8::new(2).unwrap(),
            parameters: RtpCodecParametersParameters::from([
                ("useinbandfec", 1u32.into()),
                ("minptime", 10u32.into()),
            ]),
            rtcp_feedback: vec![],
        };

        let video_feedback = || {
            vec![
                RtcpFeedback::Nack,
                RtcpFeedback::NackPli,
                RtcpFeedback::CcmFir,
                RtcpFeedback::GoogRemb,
                RtcpFeedback::TransportCc,
            ]
        };

        let vp8_codec = RtpCodecCapability::Video {
            mime_type: MimeTypeVideo::Vp8,
            preferred_payload_type: None,
            clock_rate: NonZeroU32::new(90000).unwrap(),
            parameters: RtpCodecParametersParameters::default(),
            rtcp_feedback: video_feedback(),
        };

        let vp9_codec = RtpCodecCapability::Video {
            mime_type: MimeTypeVideo::Vp9,
            preferred_payload_type: None,
            clock_rate: NonZeroU32::new(90000).unwrap(),
            parameters: RtpCodecParametersParameters::from([("profile-id", 2u32.into())]),
            rtcp_feedback: video_feedback(),
        };

        let h264_codec = RtpCodecCapability::Video {
            mime_type: MimeTypeVideo::H264,
            preferred_payload_type: None,
            clock_rate: NonZeroU32::new(90000).unwrap(),
            parameters: RtpCodecParametersParameters::from([
                ("packetization-mode", 1u32.into()),
                ("profile-level-id", "4d0032".into()),
                ("level-asymmetry-allowed", 1u32.into()),
            ]),
            rtcp_feedback: video_feedback(),
        };

        let router_options =
            RouterOptions::new(vec![audio_codec, vp8_codec, vp9_codec, h264_codec]);
        let router = worker.create_router(router_options).await.unwrap();

        logger::log_info(&format!(
            "Router {} running...",
            config.channel_name().clone()
        ));

        Self {
            router,
            name: config.channel_name().clone(),
            config: config.clone(),
            client_count: Arc::new(AtomicUsize::new(0)),
            clients: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    pub fn get_rtp_capabilities(&self) -> RtpCapabilitiesFinalized {
        self.router.rtp_capabilities().clone()
    }

    pub async fn remove_client(&self, client: &Client) {
        let session = client.session().clone().unwrap();
        logger::log_info(&format!(
            "Client #{} has logged out.",
            session.display_name()
        ));

        self.client_count.fetch_sub(1, Ordering::Relaxed);
        self.clients.write().await.remove(client.uuid());

        for client in self.clients.read().await.values() {
            let uuid = Uuid::new_v4().to_string();
            client.send(WsResponse {
                kind: WsResponseKind::RemoveClient {
                    uuid: client.uuid().clone(),
                },
                transaction_uuid: uuid,
            });
        }
    }

    pub async fn add_client(&self, client: Client) {
        let session = client.session().clone().unwrap();
        logger::log_info(&format!(
            "Client #{} has logged in.",
            session.display_name()
        ));
        self.clients
            .write()
            .await
            .insert(client.uuid().clone(), client);

        for client in self.clients.read().await.values() {
            let uuid = Uuid::new_v4().to_string();
            client.send(WsResponse {
                kind: WsResponseKind::AddClient {
                    client: ClientState {
                        display_name: session.display_name().clone(),
                        avatar: session.avatar().clone(),
                        is_admin: *session.is_admin(),
                        uuid: client.uuid().clone(),
                        deafened: client.is_deafened().load(Ordering::Relaxed),
                        muted: client.is_muted().load(Ordering::Relaxed),
                        is_force_deafened: client.is_force_deafened().load(Ordering::Relaxed),
                        is_force_muted: client.is_force_muted().load(Ordering::Relaxed),
                        producer_id: client.producer_id().read().await.clone()
                    }
                },
                transaction_uuid: uuid,
            });
        }
    }

    pub async fn create_transport(&self, client: &Client) -> WebRtcTransport {
        let mut options = WebRtcTransportOptions::new_with_server(
            client.mediasoup_manager().webrtc_server().clone(),
        );

        options.enable_tcp = true;
        options.enable_udp = true;

        let tcp = self.config.protocol_mode() == "tcp";
        options.prefer_udp = !tcp;
        options.prefer_tcp = tcp;

        let transport = self.router.create_webrtc_transport(options).await.unwrap();
        transport
    }
}
