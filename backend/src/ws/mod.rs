// src/ws/mod.rs
use actix::prelude::*;
use actix_web::{web, HttpRequest, HttpResponse, Error};
use actix_web_actors::ws;
use std::collections::HashSet;

#[derive(Message)]
#[rtype(result = "()")]
pub struct BroadcastMessage(pub String);

/// WebSocket server holding connected client sessions
pub struct WsServer {
    sessions: HashSet<Addr<WsSession>>,
}

impl WsServer {
    pub fn new() -> Self {
        Self {
            sessions: HashSet::new(),
        }
    }
}

impl Actor for WsServer {
    type Context = Context<Self>;
}

/// Handle broadcast messages from Kafka or internal system
impl Handler<BroadcastMessage> for WsServer {
    type Result = ();

    fn handle(&mut self, msg: BroadcastMessage, _: &mut Context<Self>) {
        for session in &self.sessions {
            session.do_send(BroadcastMessage(msg.0.clone()));
        }
    }
}

/// WebSocket session for a single client
pub struct WsSession {
    server: Addr<WsServer>,
}

impl Actor for WsSession {
    type Context = ws::WebsocketContext<Self>;

    fn started(&mut self, ctx: &mut Self::Context) {
        // Register this client with the server
        self.server.do_send(RegisterClient(ctx.address()));
    }

    fn stopped(&mut self, _: &mut Self::Context) {
        // Nothing needed here; server unregister handled via message or Drop
    }
}

#[derive(Message)]
#[rtype(result = "()")]
struct RegisterClient(Addr<WsSession>);

#[derive(Message)]
#[rtype(result = "()")]
struct UnregisterClient(Addr<WsSession>);

impl Handler<RegisterClient> for WsServer {
    type Result = ();

    fn handle(&mut self, msg: RegisterClient, _: &mut Context<Self>) {
        self.sessions.insert(msg.0);
    }
}

impl Handler<UnregisterClient> for WsServer {
    type Result = ();

    fn handle(&mut self, msg: UnregisterClient, _: &mut Context<Self>) {
        self.sessions.remove(&msg.0);
    }
}

impl Handler<BroadcastMessage> for WsSession {
    type Result = ();

    fn handle(&mut self, msg: BroadcastMessage, ctx: &mut ws::WebsocketContext<Self>) {
        ctx.text(msg.0);
    }
}

/// Required for WebSocket message handling
impl StreamHandler<Result<ws::Message, ws::ProtocolError>> for WsSession {
    fn handle(&mut self, msg: Result<ws::Message, ws::ProtocolError>, ctx: &mut ws::WebsocketContext<Self>) {
        match msg {
            Ok(ws::Message::Ping(msg)) => ctx.pong(&msg),
            Ok(ws::Message::Pong(_)) => {},
            Ok(ws::Message::Text(text)) => ctx.text(text), // echo text messages
            Ok(ws::Message::Binary(bin)) => ctx.binary(bin),
            Ok(ws::Message::Close(reason)) => {
                ctx.close(reason);
                ctx.stop();
            }
            _ => {}
        }
    }
}

/// Handle websocket connection
pub async fn ws_index(
    req: HttpRequest,
    stream: web::Payload,
    srv: web::Data<Addr<WsServer>>,
) -> Result<HttpResponse, Error> {
    let session = WsSession {
        server: srv.get_ref().clone(),
    };
    ws::start(session, &req, stream)
}
