use std::{
    collections::HashMap,
    num::{NonZeroU8, NonZeroU32},
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicUsize, Ordering},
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
use mlua::{Table, UserData};
use tokio::sync::RwLock;
use uuid::Uuid;

use crate::{
    utils::{config::Config, logger},
    ws::{
        body::{WsResponse, WsResponseKind},
        client::Client,
        states::ClientState,
    },
};

#[derive(Clone, Getters, Debug)]
#[getset(get = "pub")]
pub struct LagoonRouter {
    router: Router,
    name: String,
    max_connected: usize,
    config: Config,
    client_count: Arc<AtomicUsize>,
    clients: Arc<RwLock<HashMap<String, Client>>>,

    has_screen_share: Arc<AtomicBool>,
    client_uuid_screen_share: Arc<RwLock<String>>,
    screen_share_uuid: Arc<RwLock<String>>,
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
            max_connected: *config.max_connected(),

            has_screen_share: Arc::new(AtomicBool::new(false)),
            client_uuid_screen_share: Arc::new(RwLock::new("".to_string())),
            screen_share_uuid: Arc::new(RwLock::new("".to_string())),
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

        if self.has_screen_share.load(Ordering::Relaxed)
            && self.client_uuid_screen_share().read().await.clone() == client.uuid().clone()
        {
            self.close_screen_share().await;
        }

        self.clients.write().await.remove(client.uuid());

        for c in self.clients.read().await.values() {
            let uuid = Uuid::new_v4().to_string();
            c.send(WsResponse {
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
            .insert(client.uuid().clone(), client.clone());

        for c in self.clients.read().await.values() {
            if c.uuid().clone() != client.uuid().clone() {
                let uuid = Uuid::new_v4().to_string();
                c.send(WsResponse {
                    kind: WsResponseKind::AddClient {
                        client: ClientState::from_client(&client).await,
                    },
                    transaction_uuid: uuid,
                });
            }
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

    pub async fn close_screen_share(&self) {
        let clients = self.clients().read().await.clone();
        let client = clients
            .get(&self.client_uuid_screen_share().read().await.clone())
            .clone();
        if let Some(c) = client {
            c.close_screen_share().await;
        }
    }
}

impl UserData for LagoonRouter {
    fn add_methods<M: mlua::prelude::LuaUserDataMethods<Self>>(methods: &mut M) {
        methods.add_async_method("get_clients", async move |_, this, ()| {
            let clients = this.clients().read().await.clone();
            Ok(clients)
        });
        methods.add_async_method("get_client", async move |_, this, uuid: String| {
            let client = this.clients().read().await.clone().get(&uuid).cloned();
            Ok(client)
        });
        methods.add_async_method("send_message", async move |lua, this, message: String| {
            let table = lua.named_registry_value::<Table>("plugin")?;
            let plugin_name = table.get::<String>("name")?;

            let clients = this.clients.read().await.clone();
            for client in clients.values() {
                client.send(WsResponse {
                    kind: WsResponseKind::Message {
                        content: message.clone(),
                        author_uuid: plugin_name.clone(),
                        author_name: table.get("display_name").unwrap_or(plugin_name.clone()),
                        author_avatar: table.get("display_avatar").map_or(
                            "/assets/default_profile_picture.png".to_string(),
                            |v: String| {
                                let base = if cfg!(debug_assertions) {
                                    "http://localhost:3030"
                                } else {
                                    ""
                                };
                                format!("{base}/plugins/{plugin_name}/{v}")
                            },
                        ),
                        author_is_admin: true,
                    },
                    transaction_uuid: Uuid::new_v4().to_string(),
                });
            }
            Ok(())
        });
    }
}
