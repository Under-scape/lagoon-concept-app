use std::{
    collections::HashMap,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};

use futures_util::{SinkExt, StreamExt};
use getset::Getters;
use mediasoup::{
    consumer::{Consumer, ConsumerOptions},
    producer::{Producer, ProducerId, ProducerOptions},
    transport::Transport,
    types::rtp_parameters::{MediaKind, RtpCapabilities, RtpParameters},
    webrtc_transport::{WebRtcTransport, WebRtcTransportRemoteParameters},
};
use mlua::{LuaSerdeExt, Table, UserData};
use tokio::{
    sync::{RwLock, mpsc::UnboundedSender},
    time::timeout,
};
use uuid::Uuid;
use warp::filters::ws::{Message, WebSocket};

use crate::{
    api::{login::SessionJwt, users::me::decode_jwt},
    mediasoup::{manager::MediaSoupManager, router::LagoonRouter},
    plugins::manager::PluginManager,
    utils::{
        config::Config,
        logger::{self, log_info},
    },
    ws::{
        body::{WsRequest, WsRequestKind, WsResponse, WsResponseKind},
        states::{ClientState, ScreenShareState},
    },
};

const IDLE_TIMEOUT: Duration = Duration::from_secs(90);

#[derive(Getters, Clone, Debug)]
#[getset(get = "pub")]
pub struct Client {
    uuid: String,
    mpsc_tx: Option<UnboundedSender<Message>>,
    session: Option<SessionJwt>,
    is_connected: Arc<AtomicBool>,
    router: LagoonRouter,
    mediasoup_manager: MediaSoupManager,
    pm: PluginManager,

    // MS
    producer_transport: Option<WebRtcTransport>,
    consumers_transport: Option<WebRtcTransport>,

    producer: Arc<RwLock<Option<Producer>>>,
    producer_screen_share: Arc<RwLock<Option<Producer>>>,

    consumers: Arc<RwLock<HashMap<ProducerId, Consumer>>>,

    // Client State
    is_force_muted: Arc<AtomicBool>,
    is_force_deafened: Arc<AtomicBool>,
    is_muted: Arc<AtomicBool>,
    is_deafened: Arc<AtomicBool>,
    disconnect_notify: Arc<tokio::sync::Notify>,

    // State
    config: Config,
}

impl Client {
    pub async fn new(
        config: Config,
        mediasoup_manager: MediaSoupManager,
        pm: PluginManager,
    ) -> Self {
        let uuid = Uuid::new_v4().to_string();

        let router = mediasoup_manager.router().read().await.clone();

        Self {
            uuid,
            mpsc_tx: None,
            config,
            router,
            mediasoup_manager,
            session: None,
            is_connected: Arc::new(AtomicBool::new(false)),
            pm,

            consumers_transport: None,
            producer_transport: None,

            producer: Arc::new(RwLock::new(None)),
            consumers: Arc::new(RwLock::new(HashMap::new())),
            producer_screen_share: Arc::new(RwLock::new(None)),

            is_force_muted: Arc::new(AtomicBool::new(false)),
            is_force_deafened: Arc::new(AtomicBool::new(false)),
            is_muted: Arc::new(AtomicBool::new(false)),
            is_deafened: Arc::new(AtomicBool::new(false)),
            disconnect_notify: Arc::new(tokio::sync::Notify::new()),
        }
    }

    pub fn send(&self, message: WsResponse) {
        if let Some(mpsc_tx) = &self.mpsc_tx {
            let _ = mpsc_tx.send(Message::text(serde_json::to_string(&message).unwrap()));
        }
    }

    pub fn send_raw(&self, message: Message) {
        if let Some(mpsc_tx) = &self.mpsc_tx {
            let _ = mpsc_tx.send(message);
        }
    }

    pub fn disconnect(&self) {
        self.disconnect_notify.notify_one();
    }

    pub async fn handle_client(mut self, ws: WebSocket) {
        let (mut tx, mut rx) = ws.split();
        let (mpsc_tx, mut mpsc_rx) = tokio::sync::mpsc::unbounded_channel();
        self.mpsc_tx = Some(mpsc_tx);

        logger::log_info(&format!(
            "New WebSocket connection ({})...",
            self.uuid.clone()
        ));

        tokio::spawn(async move {
            while let Some(result) = mpsc_rx.recv().await {
                let is_close = result.is_close();
                let _ = tx.send(result).await;
                if is_close {
                    let _ = tx.close().await;
                    break;
                }
            }
        });

        loop {
            tokio::select! {
                _ = self.disconnect_notify.notified() => {
                    self.send_raw(Message::close_with(4000 as u16, "force_closed"));
                    break;
                }
                polled = timeout(IDLE_TIMEOUT, rx.next()) => {
                    let Ok(Some(result)) = polled else { break; };
                    match result {
                        Ok(msg) => {
                            if let Ok(message) = msg.to_str() {
                                let req: Result<WsRequest, serde_json::Error> =
                                    serde_json::from_str(message);

                                if let Ok(req) = req {
                                    let uuid = req.transaction_uuid;

                                    let breakable = match req.kind {
                                        WsRequestKind::Ping {} => {
                                            self.send(WsResponse { kind: WsResponseKind::Pong {}, transaction_uuid: uuid.clone() });
                                            false
                                        }
                                        WsRequestKind::Auth { jwt } => {
                                            let session = decode_jwt(self.config.clone(), jwt);
                                            if let Some(session) = session
                                                && self.router.clients().read().await.values().len()
                                                    < *self.config.max_connected()
                                            {
                                                self.session = Some(session);

                                                self.is_connected.store(true, Ordering::Relaxed);
                                                self.router.add_client(self.clone()).await;
                                                self.pm.on_client_connect(self.clone()).await;

                                                self.send(WsResponse {
                                                    kind: WsResponseKind::Auth {
                                                        success: true,
                                                        uuid: Some(self.uuid.clone()),
                                                    },
                                                    transaction_uuid: uuid.clone(),
                                                });
                                                false
                                            } else {
                                                log_info(&format!("Login failed. ({})", self.uuid.clone()));
                                                self.send(WsResponse {
                                                    kind: WsResponseKind::Auth {
                                                        success: false,
                                                        uuid: None,
                                                    },
                                                    transaction_uuid: uuid.clone(),
                                                });
                                                true
                                            }
                                        }
                                        WsRequestKind::RtpCapabilities {} => {
                                            if self.is_connected.load(Ordering::Relaxed) {
                                                self.send(WsResponse {
                                                    kind: WsResponseKind::RtpCapabilities {
                                                        rtp_capabilities: self
                                                            .router
                                                            .get_rtp_capabilities(),
                                                    },
                                                    transaction_uuid: uuid.clone(),
                                                });
                                                false
                                            } else {
                                                true
                                            }
                                        }
                                        WsRequestKind::CreateTransport { is_producer } => {
                                            if self.is_connected.load(Ordering::Relaxed) {
                                                let transport = self.router.create_transport(&self).await;
                                                let is_success =
                                                    self.set_transport(transport.clone(), is_producer);
                                                if is_success {
                                                    self.send(WsResponse {
                                                        kind: WsResponseKind::CreateTransport {
                                                            id: transport.id(),
                                                            ice_parameters: transport
                                                                .ice_parameters()
                                                                .clone(),
                                                            ice_candidates: transport
                                                                .ice_candidates()
                                                                .clone(),
                                                            dtls_parameters: transport
                                                                .dtls_parameters()
                                                                .clone(),
                                                        },
                                                        transaction_uuid: uuid.clone(),
                                                    });

                                                    false
                                                } else {
                                                    true
                                                }
                                            } else {
                                                true
                                            }
                                        }
                                        WsRequestKind::ConnectTransport {
                                            is_producer,
                                            dtls_parameters,
                                        } => {
                                            let transport = if is_producer {
                                                &self.producer_transport
                                            } else {
                                                &self.consumers_transport
                                            };

                                            if let Some(transport) = transport {
                                                let success = transport
                                                    .connect(WebRtcTransportRemoteParameters {
                                                        dtls_parameters,
                                                    })
                                                    .await;

                                                if !success.is_err() {
                                                    self.send(WsResponse {
                                                        kind: WsResponseKind::ConnectTransport {},
                                                        transaction_uuid: uuid.clone(),
                                                    });
                                                    false
                                                } else {
                                                    true
                                                }
                                            } else {
                                                false
                                            }
                                        }
                                        WsRequestKind::Produce {
                                            kind,
                                            rtp_parameters,
                                        } => {
                                            if self.is_connected.load(Ordering::Relaxed) {
                                                if kind == MediaKind::Video
                                                    && (self
                                                        .router
                                                        .client_uuid_screen_share()
                                                        .read()
                                                        .await
                                                        .clone()
                                                        != self.uuid
                                                        || self
                                                            .router
                                                            .has_screen_share()
                                                            .load(Ordering::Relaxed))
                                                {
                                                    true
                                                } else {
                                                    let success = self.produce(kind, rtp_parameters).await;
                                                    if success {
                                                        let producer = match kind {
                                                            MediaKind::Audio => {
                                                                self.producer().read().await.clone()
                                                            }
                                                            MediaKind::Video => self
                                                                .producer_screen_share
                                                                .read()
                                                                .await
                                                                .clone(),
                                                        };

                                                        if let Some(producer) = producer {
                                                            self.send(WsResponse {
                                                                kind: WsResponseKind::Produce {
                                                                    id: producer.id(),
                                                                },
                                                                transaction_uuid: uuid.clone(),
                                                            });

                                                            false
                                                        } else {
                                                            true
                                                        }
                                                    } else {
                                                        true
                                                    }
                                                }
                                            } else {
                                                true
                                            }
                                        }
                                        WsRequestKind::Consume {
                                            producer_id,
                                            rtp_capabilities,
                                        } => {
                                            if self.is_connected.load(Ordering::Relaxed) {
                                                let consumer =
                                                    self.consume(producer_id, rtp_capabilities).await;
                                                if let Some(consumer) = consumer {
                                                    self.send(WsResponse {
                                                        kind: WsResponseKind::Consume {
                                                            consumer_id: consumer.id(),
                                                            kind: consumer.kind(),
                                                            rtp_parameters: consumer
                                                                .rtp_parameters()
                                                                .clone(),
                                                        },
                                                        transaction_uuid: uuid.clone(),
                                                    });
                                                }
                                                false
                                            } else {
                                                true
                                            }
                                        }
                                        WsRequestKind::FetchClients {} => {
                                            if self.is_connected.load(Ordering::Relaxed) {
                                                let router_clients =
                                                    self.router.clients().read().await.clone();

                                                let mut clients: Vec<ClientState> = vec![];
                                                for client in router_clients.values() {
                                                    if client.uuid().clone() != self.uuid().clone() {
                                                        clients
                                                            .push(ClientState::from_client(&client).await);
                                                    }
                                                }

                                                if self.router.has_screen_share().load(Ordering::Relaxed) {
                                                    let clients =
                                                        self.router().clients().read().await.clone();
                                                    let client_sc = clients
                                                        .get(
                                                            &self
                                                                .router
                                                                .client_uuid_screen_share()
                                                                .read()
                                                                .await
                                                                .clone(),
                                                        )
                                                        .unwrap();

                                                    let producer = client_sc
                                                        .producer_screen_share()
                                                        .read()
                                                        .await
                                                        .clone();
                                                    if let Some(producer) = producer {
                                                        self.send(WsResponse {
                                                            kind: WsResponseKind::ScreenShare {
                                                                status: ScreenShareState::START,
                                                                uuid: Some(
                                                                    self.router
                                                                        .screen_share_uuid()
                                                                        .read()
                                                                        .await
                                                                        .clone(),
                                                                ),
                                                                producer_id: Some(producer.id()),
                                                                client_uuid: client_sc.uuid().clone(),
                                                            },
                                                            transaction_uuid: Uuid::new_v4().to_string(),
                                                        });
                                                    }
                                                }

                                                self.send(WsResponse {
                                                    kind: WsResponseKind::FetchClients { clients },
                                                    transaction_uuid: uuid.clone(),
                                                });
                                            }

                                            false
                                        }
                                        WsRequestKind::SyncClientState {
                                            is_muted,
                                            is_deafened,
                                        } => {
                                            self.is_muted.store(is_muted, Ordering::Relaxed);
                                            self.is_deafened.store(is_deafened, Ordering::Relaxed);
                                            self.apply_mute_state().await;
                                            self.apply_deafen_state().await;
                                            let router_clients = self.router.clients().read().await.clone();
                                            for c in router_clients.values() {
                                                c.send(WsResponse {
                                                    kind: WsResponseKind::SyncClientState {
                                                        client: ClientState::from_client(&self).await,
                                                    },
                                                    transaction_uuid: uuid.clone(),
                                                });
                                            }
                                            false
                                        }
                                        WsRequestKind::ScreenShare { status } => {
                                            if self.is_connected.load(Ordering::Relaxed) {
                                                match status {
                                                    ScreenShareState::START => {
                                                        if !self
                                                            .router
                                                            .has_screen_share()
                                                            .load(Ordering::Relaxed)
                                                            && self
                                                                .router
                                                                .client_uuid_screen_share()
                                                                .read()
                                                                .await
                                                                .clone()
                                                                .len()
                                                                == 0
                                                            || *self.session.clone().unwrap().is_admin()
                                                        {
                                                            if self
                                                                .router
                                                                .has_screen_share()
                                                                .load(Ordering::Relaxed)
                                                            {
                                                                self.router.close_screen_share().await;
                                                            }
                                                            *self
                                                                .router
                                                                .client_uuid_screen_share()
                                                                .write()
                                                                .await = self.uuid.clone();
                                                            let screen_share_uuid =
                                                                Uuid::new_v4().to_string();
                                                            *self
                                                                .router
                                                                .screen_share_uuid()
                                                                .write()
                                                                .await = screen_share_uuid.clone();
                                                            self.send(WsResponse {
                                                                kind: WsResponseKind::ScreenShare {
                                                                    status: ScreenShareState::ACCEPT,
                                                                    producer_id: None,
                                                                    client_uuid: self.uuid.clone(),
                                                                    uuid: Some(screen_share_uuid),
                                                                },
                                                                transaction_uuid: uuid.clone(),
                                                            });
                                                        } else {
                                                            self.send(WsResponse {
                                                                kind: WsResponseKind::ScreenShare {
                                                                    status: ScreenShareState::REJECT,
                                                                    producer_id: None,
                                                                    client_uuid: self.uuid.clone(),
                                                                    uuid: None,
                                                                },
                                                                transaction_uuid: uuid.clone(),
                                                            });
                                                        }
                                                    }
                                                    ScreenShareState::STOP => {
                                                        self.close_screen_share().await;
                                                        self.send(WsResponse {
                                                            kind: WsResponseKind::ScreenShare {
                                                                status: ScreenShareState::ACCEPT,
                                                                producer_id: None,
                                                                client_uuid: self.uuid.clone(),
                                                                uuid: None,
                                                            },
                                                            transaction_uuid: uuid.clone(),
                                                        });
                                                    }
                                                    _ => {
                                                        self.send(WsResponse {
                                                            kind: WsResponseKind::ScreenShare {
                                                                status: ScreenShareState::REJECT,
                                                                producer_id: None,
                                                                client_uuid: self.uuid.clone(),
                                                                uuid: None,
                                                            },
                                                            transaction_uuid: uuid.clone(),
                                                        });
                                                    }
                                                };
                                                false
                                            } else {
                                                true
                                            }
                                        }
                                        WsRequestKind::Message { content } => {
                                            if content.len() < 255 && content.len() > 0 {
                                                if self.is_connected.load(Ordering::Relaxed) {
                                                    let session = self.session.clone().unwrap();
                                                    let cancel = self
                                                        .pm
                                                        .on_message(
                                                            content.clone(),
                                                            session.id().clone(),
                                                            self.uuid.clone(),
                                                            session.display_name().clone(),
                                                            session.avatar().clone(),
                                                            session.is_admin().clone(),
                                                        )
                                                        .await;

                                                    if !cancel {
                                                        let clients =
                                                            self.router.clients().read().await.clone();

                                                        for c in clients.values() {
                                                            c.send(WsResponse {
                                                                kind: WsResponseKind::Message {
                                                                    content: content.clone(),
                                                                    author_uuid: self.uuid.clone(),
                                                                    author_name: session
                                                                        .display_name()
                                                                        .clone(),
                                                                    author_avatar: session.avatar().clone(),
                                                                    author_is_admin: *session.is_admin(),
                                                                },
                                                                transaction_uuid: uuid.clone(),
                                                            });
                                                        }
                                                    }
                                                }

                                                false
                                            } else {
                                                self.send(WsResponse {
                                                    kind: WsResponseKind::Message {
                                                        content: "Your message must be between 1 and 255 characters long!".to_string(),
                                                        author_uuid: "SYSTEM".to_string(),
                                                        author_name: "Lagoon".to_string(),
                                                        author_avatar: "/assets/default_profile_picture.png".to_string(),
                                                        author_is_admin: true
                                                    },
                                                    transaction_uuid: uuid.clone(),
                                                });
                                                false
                                            }
                                        }
                                        WsRequestKind::PluginEvent { plugin, content } => {
                                            self.pm
                                                .on_plugin_event(plugin.clone(), content.clone(), self.uuid.clone())
                                                .await;
                                            false
                                        }
                                    };

                                    // End of match ===========================================

                                    if breakable {
                                        break;
                                    }
                                }
                            }
                        }
                        Err(_) => break,
                    };
                }
            }
        }

        if self.is_connected.swap(false, Ordering::Relaxed) {
            self.router.remove_client(&self).await;
        }

        self.pm.on_client_disconnect(self.clone()).await;
        logger::log_info(&format!(
            "Closing the connection ({})...",
            self.uuid.clone()
        ));
    }

    // ==================================================================================

    pub fn set_transport(&mut self, transport: WebRtcTransport, is_producer: bool) -> bool {
        if is_producer && self.producer_transport.is_none() {
            self.producer_transport = Some(transport);
            return true;
        } else if !is_producer && self.consumers_transport.is_none() {
            self.consumers_transport = Some(transport);
            return true;
        }

        false
    }

    pub async fn produce(&mut self, kind: MediaKind, rtp_parameters: RtpParameters) -> bool {
        if let Some(transport) = self.producer_transport.clone() {
            if (self.producer.read().await.clone().is_none() && kind == MediaKind::Audio)
                || (self.producer_screen_share.read().await.clone().is_none()
                    && kind == MediaKind::Video)
            {
                let result = transport
                    .produce(ProducerOptions::new(kind, rtp_parameters))
                    .await;

                if let Some(producer) = result.ok() {
                    let _ = producer.resume().await;

                    match kind {
                        MediaKind::Audio => {
                            if self.is_muted.load(Ordering::Relaxed)
                                || self.is_force_muted.load(Ordering::Relaxed)
                            {
                                let _ = producer.pause().await;
                            }

                            *self.producer.write().await = Some(producer);
                            let state = ClientState::from_client(&self).await;
                            for c in self.router.clients().read().await.values() {
                                c.send(WsResponse {
                                    kind: WsResponseKind::SyncClientState {
                                        client: state.clone(),
                                    },
                                    transaction_uuid: Uuid::new_v4().to_string(),
                                });
                            }
                        }
                        MediaKind::Video => {
                            self.router
                                .has_screen_share()
                                .store(true, Ordering::Relaxed);
                            *self.producer_screen_share.write().await = Some(producer.clone());
                            for c in self.router.clients().read().await.values() {
                                if c.uuid().clone() != self.uuid {
                                    c.send(WsResponse {
                                        kind: WsResponseKind::ScreenShare {
                                            status: ScreenShareState::START,
                                            producer_id: Some(producer.id()),
                                            client_uuid: self.uuid.clone(),
                                            uuid: Some(
                                                self.router
                                                    .screen_share_uuid()
                                                    .read()
                                                    .await
                                                    .clone(),
                                            ),
                                        },
                                        transaction_uuid: Uuid::new_v4().to_string(),
                                    });
                                }
                            }
                        }
                    };
                    return true;
                }
            }
        }
        false
    }

    pub async fn consume(
        &mut self,
        producer_id: ProducerId,
        rtp_capabilities: RtpCapabilities,
    ) -> Option<Consumer> {
        if let Some(transport) = &self.consumers_transport {
            let consumer = transport
                .consume(ConsumerOptions::new(producer_id, rtp_capabilities))
                .await;

            return match consumer {
                Ok(consumer) => {
                    self.consumers
                        .write()
                        .await
                        .insert(producer_id, consumer.clone());

                    if consumer.kind() == MediaKind::Audio {
                        if self.is_deafened.load(Ordering::Relaxed)
                            || self.is_force_deafened.load(Ordering::Relaxed)
                        {
                            let _ = consumer.pause().await;
                        } else {
                            let _ = consumer.resume().await;
                        }
                    }

                    Some(consumer)
                }
                Err(e) => {
                    logger::log_error(&e.to_string());

                    None
                }
            };
        }

        logger::log_error(&format!("No consumer transport for {}", self.uuid));
        None
    }
    
    pub async fn apply_mute_state(&self) {
        if let Some(producer) = self.producer.read().await.clone() {
            if self.is_muted.load(Ordering::Relaxed) || self.is_force_muted.load(Ordering::Relaxed)
            {
                let _ = producer.pause().await;
            } else {
                let _ = producer.resume().await;
            }
        }
    }

    pub async fn apply_deafen_state(&self) {
        let deafened = self.is_deafened.load(Ordering::Relaxed)
            || self.is_force_deafened.load(Ordering::Relaxed);
        for c in self.consumers.read().await.values() {
            if deafened {
                let _ = c.pause().await;
            } else {
                let _ = c.resume().await;
            }
        }
    }

    pub async fn close_screen_share(&self) {
        *self.producer_screen_share.write().await = None;
        *self.router.client_uuid_screen_share().write().await = "".to_string();
        self.router
            .has_screen_share()
            .store(false, Ordering::Relaxed);

        for c in self.router.clients().read().await.values() {
            if c.uuid().clone() != self.uuid {
                c.send(WsResponse {
                    kind: WsResponseKind::ScreenShare {
                        status: ScreenShareState::STOP,
                        client_uuid: self.uuid.clone(),
                        producer_id: None,
                        uuid: Some(self.router.screen_share_uuid().read().await.clone()),
                    },
                    transaction_uuid: Uuid::new_v4().to_string(),
                });
            }
        }
    }
}

impl UserData for Client {
    fn add_fields<F: mlua::prelude::LuaUserDataFields<Self>>(fields: &mut F) {
        // Session (Cannot change)
        fields.add_field_method_get("uuid", |_, this| Ok(this.uuid.clone()));
        fields.add_field_method_get("id", |_, this| {
            Ok(this.session().as_ref().map(|s| s.id().clone()))
        });
        fields.add_field_method_get("display_name", |_, this| {
            Ok(this.session().as_ref().map(|s| s.display_name().clone()))
        });
        fields.add_field_method_get("avatar", |_, this| {
            Ok(this.session().as_ref().map(|s| s.avatar().clone()))
        });
        fields.add_field_method_get("is_admin", |_, this| {
            Ok(this.session().as_ref().map(|s| *s.is_admin()))
        });
        fields.add_field_method_get("is_connected", |_, this| {
            Ok(this.is_connected.load(Ordering::Relaxed))
        });

        // Client
        fields.add_field_method_get("is_muted", |_, this| {
            Ok(this.is_muted.load(Ordering::Relaxed))
        });
        fields.add_field_method_get("is_deafened", |_, this| {
            Ok(this.is_deafened.load(Ordering::Relaxed))
        });

        // Force
        fields.add_field_method_get("is_force_muted", |_, this| {
            Ok(this.is_force_muted.load(Ordering::Relaxed))
        });
        fields.add_field_method_get("is_force_deafened", |_, this| {
            Ok(this.is_force_deafened.load(Ordering::Relaxed))
        });
    }

    fn add_methods<M: mlua::prelude::LuaUserDataMethods<Self>>(methods: &mut M) {
        methods.add_async_method("set_force_muted", async move |_, this, value: bool| {
            if this.is_connected.load(Ordering::Relaxed) {
                this.is_force_muted.store(value, Ordering::Relaxed);
                this.apply_mute_state().await;
                let router_clients = this.router.clients().read().await.clone();
                for c in router_clients.values() {
                    c.send(WsResponse {
                        kind: WsResponseKind::SyncClientState {
                            client: ClientState::from_client(&this).await,
                        },
                        transaction_uuid: Uuid::new_v4().to_string(),
                    });
                }
                Ok(())
            } else {
                Err(mlua::Error::runtime(
                    "You cannot perform an action on a disconnected client!",
                ))
            }
        });
        methods.add_async_method("set_force_deafened", async move |_, this, value: bool| {
            if this.is_connected.load(Ordering::Relaxed) {
                this.is_force_deafened.store(value, Ordering::Relaxed);
                this.apply_deafen_state().await;
                let router_clients = this.router.clients().read().await.clone();
                for c in router_clients.values() {
                    c.send(WsResponse {
                        kind: WsResponseKind::SyncClientState {
                            client: ClientState::from_client(&this).await,
                        },
                        transaction_uuid: Uuid::new_v4().to_string(),
                    });
                }
                Ok(())
            } else {
                Err(mlua::Error::runtime(
                    "You cannot perform an action on a disconnected client!",
                ))
            }
        });
        methods.add_async_method(
            "send_plugin_event",
            async move |lua, this, value: mlua::Value| {
                if this.is_connected.load(Ordering::Relaxed) {
                    let table = lua.named_registry_value::<Table>("plugin")?;
                    let plugin_name = table.get::<String>("name")?;
                    this.send(WsResponse {
                        kind: WsResponseKind::PluginEvent {
                            plugin: plugin_name,
                            content: lua.from_value(value)?,
                        },
                        transaction_uuid: Uuid::new_v4().to_string(),
                    });
                    Ok(())
                } else {
                    Err(mlua::Error::runtime(
                        "You cannot perform an action on a disconnected client!",
                    ))
                }
            },
        );
        methods.add_async_method("send_message", async move |lua, this, message: String| {
            if this.is_connected.load(Ordering::Relaxed) {
                let table = lua.named_registry_value::<Table>("plugin")?;
                let plugin_name = table.get::<String>("name")?;
                this.send(WsResponse {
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
                Ok(())
            } else {
                Err(mlua::Error::runtime(
                    "You cannot perform an action on a disconnected client!",
                ))
            }
        });
        methods.add_method("disconnect", move |_, this, ()| {
            this.disconnect();
            Ok(())
        });
    }
}
