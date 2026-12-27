use super::{session_event, Connection, Event, Session, RIOT_GAMES_CERTIFICATE};
use base64::{engine::general_purpose::STANDARD, Engine};
use native_tls::{Certificate, TlsConnector, TlsStream};
use serde::Deserialize;
use std::{
    io::{ErrorKind, Read, Write},
    net::{Ipv4Addr, TcpStream},
    time::{Duration, Instant},
};
use tungstenite::{
    client::{client_with_config, IntoClientRequest},
    http::header::{HeaderValue, AUTHORIZATION},
    protocol::WebSocketConfig,
    Message, WebSocket,
};

const TOPIC: &str = "OnJsonApiEvent_lol-champ-select_v1_session";
const SESSION: &str = "/lol-champ-select/v1/session";
type Socket = WebSocket<TlsStream<TcpStream>>;

pub(super) fn subscribe(lcu: &Connection) -> Option<Socket> {
    let timeout = Duration::from_secs(1);
    let tcp = TcpStream::connect_timeout(&(Ipv4Addr::LOCALHOST, lcu.port).into(), timeout).ok()?;
    tcp.set_read_timeout(Some(timeout)).ok()?;
    tcp.set_write_timeout(Some(timeout)).ok()?;
    let tls = TlsConnector::builder()
        .disable_built_in_roots(true)
        .add_root_certificate(Certificate::from_pem(RIOT_GAMES_CERTIFICATE.as_bytes()).ok()?)
        .build()
        .ok()?
        .connect("127.0.0.1", tcp)
        .ok()?;

    // Upgrade the already verified loopback connection; never follow redirects.
    let mut request = format!("wss://127.0.0.1:{}/", lcu.port)
        .into_client_request()
        .ok()?;
    let encoded = STANDARD.encode(format!("riot:{}", lcu.token));
    let mut auth = HeaderValue::from_str(&format!("Basic {encoded}")).ok()?;
    auth.set_sensitive(true);
    request.headers_mut().insert(AUTHORIZATION, auth);
    let config = WebSocketConfig::default()
        .read_buffer_size(8192)
        .write_buffer_size(0)
        .max_message_size(Some(1024 * 1024))
        .max_frame_size(Some(1024 * 1024));
    let (mut socket, _) = client_with_config(request, tls, Some(config)).ok()?;
    socket
        .send(Message::text(format!(r#"[5,"{TOPIC}"]"#)))
        .ok()?;
    Some(socket)
}

#[derive(Deserialize)]
struct Notification {
    uri: String,
    #[serde(flatten)]
    change: Change,
}

#[derive(Deserialize)]
#[serde(tag = "eventType")]
enum Change {
    #[serde(alias = "Create")]
    Update {
        data: Session,
    },
    Delete,
}

fn notification(text: &str) -> Option<Event> {
    let (code, topic, notice): (u8, &str, Notification) = serde_json::from_str(text).ok()?;
    if code != 8 || topic != TOPIC || notice.uri != SESSION {
        return None;
    }
    Some(match notice.change {
        Change::Delete => Event::Lobby,
        Change::Update { data } => session_event(data),
    })
}

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Interrupt {
    Check,
    Disconnected,
}

type Update = Result<Event, Interrupt>;

pub(super) fn reconcile(
    update: Update,
    current: &Event,
    poll: impl FnOnce() -> Option<Event>,
) -> (Option<Event>, bool) {
    match update {
        Ok(event) => (Some(event), true),
        Err(reason) => {
            let snapshot = poll();
            let keep_stream = reason == Interrupt::Check && snapshot.as_ref() == Some(current);
            (snapshot, keep_stream)
        }
    }
}

pub(super) fn next(socket: &mut Socket, current: &Event) -> Update {
    let wait = if matches!(current, Event::Lobby) {
        5
    } else {
        2
    };
    let deadline = Instant::now() + Duration::from_secs(wait);
    read_update(socket, |stream| {
        let left = deadline.checked_duration_since(Instant::now())?;
        stream.get_ref().set_read_timeout(Some(left)).ok()
    })
}

fn read_update<S: Read + Write>(
    socket: &mut WebSocket<S>,
    timeout: impl Fn(&S) -> Option<()>,
) -> Update {
    loop {
        if timeout(socket.get_ref()).is_none() {
            return Err(Interrupt::Check);
        }
        match socket.read() {
            Ok(Message::Text(text)) => {
                if let Some(event) = notification(&text) {
                    return Ok(event);
                }
            }
            Ok(Message::Close(_)) => return Err(Interrupt::Disconnected),
            Ok(_) => continue,
            Err(tungstenite::Error::Io(err))
                if matches!(err.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) =>
            {
                return Err(Interrupt::Check)
            }
            Err(_) => return Err(Interrupt::Disconnected),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;
    use tungstenite::protocol::Role;

    fn frame(kind: &str, data: &str) -> String {
        format!(r#"[8,"{TOPIC}",{{"uri":"{SESSION}","eventType":"{kind}","data":{data}}}]"#)
    }

    #[test]
    fn only_accept_session_notifications() {
        let delete = frame("Delete", "{}");
        assert_eq!(notification(&delete), Some(Event::Lobby));
        assert_eq!(notification(&delete.replace(TOPIC, "other")), None);
        assert_eq!(notification(&delete.replace(SESSION, "/other")), None);
        assert_eq!(notification(&delete.replace("[8,", "[5,")), None);
        assert_eq!(notification(&frame("Update", "{}")), None);
        assert_eq!(notification("not JSON"), None);
    }

    #[test]
    fn reconcile_only_polls_on_interrupt_and_preserves_live_state() {
        let draft = super::super::parse_session(br#"{"myTeam":[],"theirTeam":[]}"#).unwrap();
        let check = || Err(Interrupt::Check);
        let poll = || Some(draft.clone());
        assert_eq!(
            reconcile(Ok(Event::Lobby), &draft, || panic!()),
            (Some(Event::Lobby), true)
        );
        assert_eq!(reconcile(check(), &draft, poll), (poll(), true));
        assert_eq!(reconcile(check(), &Event::Lobby, poll), (poll(), false));
        assert_eq!(
            reconcile(Err(Interrupt::Disconnected), &draft, poll),
            (poll(), false)
        );
    }

    #[test]
    fn websocket_timeout_then_session_changes_and_close() {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let tcp = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
        let (peer, _) = listener.accept().unwrap();
        let mut client = WebSocket::from_raw_socket(tcp, Role::Client, None);
        let mut server = WebSocket::from_raw_socket(peer, Role::Server, None);
        let read = |client: &mut WebSocket<TcpStream>| {
            read_update(client, |s| {
                s.set_read_timeout(Some(Duration::from_millis(200))).ok()
            })
        };
        assert_eq!(read(&mut client), Err(Interrupt::Check));
        server.send(Message::text("[0] ")).unwrap();
        for (kind, data) in [
            ("Create", r#"{"myTeam":[],"theirTeam":[]}"#),
            (
                "Update",
                r#"{"myTeam":[{"championId":103}],"theirTeam":[],"bans":{"myTeamBans":[238]}}"#,
            ),
        ] {
            server.send(Message::text(frame(kind, data))).unwrap();
            let Ok(event) = read(&mut client) else {
                panic!("expected session")
            };
            assert_eq!(Some(event), super::super::parse_session(data.as_bytes()));
        }
        server.send(Message::text(frame("Delete", "null"))).unwrap();
        assert_eq!(read(&mut client), Ok(Event::Lobby));
        server.close(None).unwrap();
        assert_eq!(read(&mut client), Err(Interrupt::Disconnected));
    }
}
