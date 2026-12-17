//! A connection where a lost packet holds up nothing that comes after it: WebTransport, which runs over UDP. A page tries
//! this first, and takes a WebSocket where UDP does not get through.
//!
//! What the world looks like now goes in datagrams. If one is lost, the next has newer news anyway. Everything that has to
//! arrive goes through one stream, in order. `quinn` does the network, and `rustls` with `ring` the encryption.

use das_net::{FromPlayer, ToPlayer, split};
use quinn::{
    Connection, Endpoint, Incoming, RecvStream, SendStream, ServerConfig, TransportConfig, VarInt,
    crypto::rustls::QuicServerConfig,
    rustls::pki_types::{CertificateDer, PrivateKeyDer, pem::PemObject},
};
use std::{
    error::Error,
    net::{SocketAddr, UdpSocket},
    path::PathBuf,
    sync::{
        Arc, Mutex, PoisonError,
        atomic::{AtomicU16, Ordering},
        mpsc::{SyncSender, TrySendError},
    },
    time::{Duration, SystemTime},
};
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};
use web_transport_proto::{ConnectRequest, ConnectResponse, Settings, http::StatusCode};

type Fallible<T> = Result<T, Box<dyn Error + Send + Sync>>;

/// The most a browser may send in one message.
const MOST_BYTES: usize = 64 * 1024;
/// Whoever has not said who they are by then is sent away.
const PATIENCE: Duration = Duration::from_secs(10);
/// Connections that have not yet shown that their address is real. With more, each has to prove it first.
const TRUSTED: usize = 64;
/// Updates that wait for a slow network, in bytes. The oldest are dropped, as they are of no use any more.
const MOST_WAITING: usize = 48 * 1024;
/// How often to look for a new certificate, and how old one that we made ourselves may get. Browsers take those for no
/// longer than two weeks.
const LOOK_AGAIN: Duration = Duration::from_secs(3600);
const MADE_LASTS: Duration = Duration::from_secs(10 * 24 * 3600);
/// A stream that belongs to a session begins with this number.
const STREAM_OF_SESSION: u64 = 0x41;

/// Where to listen, and who we are.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Quick {
    /// Such as `0.0.0.0:443`. A web server before this one cannot pass it on, so people have to reach it directly.
    pub address: String,
    /// The files with the certificate and its key, as text (PEM). Without them the server makes one of its own, which
    /// only our own page trusts.
    pub certificate: Option<(PathBuf, PathBuf)>,
}

/// How a page finds us.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Way {
    /// If it is not where the page came from.
    host: Option<String>,
    port: u16,
    /// The fingerprint of a certificate that nobody else vouches for.
    print: Option<String>,
}

/// The words of a page that wants to play.
pub(crate) struct Asked {
    pub invitation: String,
    pub page: String,
}

/// What the server wants to say to a player, on a thread of its own. It ends when the player should go.
pub(crate) trait Door: Send + Sync + 'static {
    /// Somebody said hello. `meet` is called at most once, with where to put what they say next.
    fn come(
        &self,
        asked: Asked,
        hello: Vec<u8>,
        say: &dyn Fn(Vec<u8>) -> bool,
        meet: &dyn Fn(SyncSender<Vec<u8>>),
    );
}

pub(crate) struct Listener {
    way: Mutex<Option<Way>>,
    /// A page has to show this. Only our own can read it, so no other website can open a connection here.
    word: String,
}

impl Listener {
    pub fn new(word: u64) -> Self {
        Self { way: Mutex::default(), word: format!("{word:016x}") }
    }

    /// What a page is told: where to go, the word, and perhaps the fingerprint of the certificate.
    pub fn describe(&self) -> Option<String> {
        let way = self.way.lock().unwrap_or_else(PoisonError::into_inner).clone()?;
        let host = way.host.unwrap_or_default();
        Some(format!("{host}:{} {} {}", way.port, self.word, way.print.unwrap_or_default()))
    }

    fn set(&self, way: Option<Way>) {
        *self.way.lock().unwrap_or_else(PoisonError::into_inner) = way;
    }

    /// Listens until the program ends. While another version of it still has the port, it tries again and again.
    pub fn listen(self: Arc<Self>, quick: Quick, door: Arc<dyn Door>) -> Result<(), String> {
        let problem =
            |error: Box<dyn Error + Send + Sync>| format!("WebTransport on {}: {error}", quick.address);
        let address: SocketAddr = quick.address.parse().map_err(|_| {
            format!("\"{}\" is not where WebTransport can listen, such as 0.0.0.0:443", quick.address)
        })?;
        // Whoever gave us a wrong certificate should hear so at the start.
        let mut proof = Proof::of(&quick, address).map_err(problem)?;
        let mut run = move || -> Fallible<()> {
            let tokio = tokio::runtime::Builder::new_current_thread().enable_all().build()?;
            tokio.block_on(async {
                let socket = loop {
                    match UdpSocket::bind(address) {
                        Ok(socket) => break socket,
                        Err(_) => tokio::time::sleep(Duration::from_secs(1)).await,
                    }
                };
                let port = socket.local_addr()?.port();
                let runtime = Arc::new(quinn::TokioRuntime);
                let endpoint =
                    Endpoint::new(Default::default(), Some(proof.config.clone()), socket, runtime)?;
                let host = (!address.ip().is_unspecified() && proof.print.is_some()).then(|| address.ip());
                let host = host.map(|ip| if ip.is_ipv6() { format!("[{ip}]") } else { ip.to_string() });
                self.set(Some(Way { host: host.clone(), port, print: proof.print.clone() }));
                let mut look = tokio::time::Instant::now() + LOOK_AGAIN;
                loop {
                    let Ok(incoming) = tokio::time::timeout_at(look, endpoint.accept()).await else {
                        look += LOOK_AGAIN;
                        if proof.is_old(&quick) {
                            match Proof::of(&quick, address) {
                                Ok(new) => {
                                    endpoint.set_server_config(Some(new.config.clone()));
                                    self.set(Some(Way {
                                        host: host.clone(),
                                        port,
                                        print: new.print.clone(),
                                    }));
                                    proof = new;
                                }
                                Err(problem) => eprintln!("PROBLEM: the old certificate stays: {problem}"),
                            }
                        }
                        continue;
                    };
                    let Some(incoming) = incoming else { return Ok(()) };
                    if endpoint.open_connections() > TRUSTED && !incoming.remote_address_validated() {
                        let _ = incoming.retry();
                        continue;
                    }
                    let (door, this) = (door.clone(), self.clone());
                    // What goes wrong with one visitor is nobody else's business.
                    tokio::spawn(async move { drop(this.meet(incoming, door).await) });
                }
            })
        };
        let start = std::thread::Builder::new().name("quick".to_owned()).spawn(move || {
            if let Err(problem) = run() {
                eprintln!("PROBLEM: WebTransport has ended, and pages use WebSockets: {problem}");
            }
        });
        start.map(drop).map_err(|error| error.to_string())
    }

    async fn meet(&self, incoming: Incoming, door: Arc<dyn Door>) -> Fallible<()> {
        let connection = incoming.await?;
        let ready = tokio::time::timeout(PATIENCE, self.shake_hands(&connection)).await;
        let Ok(Ok(mut visit)) = ready else {
            connection.close(VarInt::from_u32(1), b"");
            return Ok(());
        };
        let Ok(hello) = tokio::time::timeout(PATIENCE, hear(&mut visit.from)).await? else {
            return Ok(());
        };
        let (say, said) = unbounded_channel();
        let (tell, told) = tokio::sync::oneshot::channel();
        let number = AtomicU16::new(0);
        let (session, asked, carrier) = (visit.session, visit.asked, connection.clone());
        std::thread::Builder::new().name("player".to_owned()).stack_size(256 * 1024).spawn(move || {
            let say = |message: Vec<u8>| send(&carrier, session, &number, &say, message);
            let tell = Mutex::new(Some(tell));
            let meet = |to| {
                let tell = tell.lock().unwrap_or_else(PoisonError::into_inner).take();
                tell.map(|tell| tell.send(to));
            };
            door.come(asked, hello, &say, &meet);
            // When this ends, so does `say`, and then the connection.
        })?;
        let mut writing = tokio::spawn(write(visit.to, said));
        if let Ok(to) = told.await {
            tokio::select! {
                _ = read(&connection, session, &mut visit.from, to) => {}
                _ = &mut writing => {}
            }
        }
        // The last words, such as why somebody cannot come in, still have to get there.
        if !writing.is_finished() {
            let _ = tokio::time::timeout(Duration::from_secs(3), &mut writing).await;
        }
        connection.close(VarInt::from_u32(0), b"");
        // It lives until now, because its end is the end of the session.
        drop(visit.control);
        Ok(())
    }

    /// What browsers want to hear before they let a page use a connection (draft-ietf-webtrans-http3).
    async fn shake_hands(&self, connection: &Connection) -> Fallible<Visit> {
        let mut settings = Settings::default();
        settings.enable_webtransport(1);
        let mut ours = connection.open_uni().await?;
        settings.write(&mut ours).await?;
        // There may be streams of other kinds, which stay empty here.
        let mut others = Vec::new();
        let theirs = loop {
            let mut stream = connection.accept_uni().await?;
            match Settings::read(&mut stream).await {
                Ok(_) => break stream,
                Err(_) if others.len() < 4 => others.push(stream),
                Err(problem) => return Err(problem.into()),
            }
        };
        let (mut answer, mut request) = connection.accept_bi().await?;
        let asked = ConnectRequest::read(&mut request).await?;
        let word = |name: &str| {
            let found = asked.url.query_pairs().find(|(key, _)| key == name);
            found.map(|(_, value)| value.into_owned()).unwrap_or_default()
        };
        if asked.url.path() != "/play" || !crate::neighbours::same(&word("word"), &self.word) {
            ConnectResponse::new(StatusCode::FORBIDDEN).write(&mut answer).await?;
            answer.finish()?;
            let _ = answer.stopped().await;
            return Err("it is not from our page".into());
        }
        ConnectResponse::new(StatusCode::OK).write(&mut answer).await?;
        let session = VarInt::from(answer.id());
        let (to, mut from) = connection.accept_bi().await?;
        let kind = web_transport_proto::VarInt::read(&mut from).await?.into_inner();
        let of = web_transport_proto::VarInt::read(&mut from).await?.into_inner();
        if kind != STREAM_OF_SESSION || of != session.into_inner() {
            return Err("the stream belongs to nothing".into());
        }
        let asked = Asked { invitation: word("with"), page: word("page") };
        let control = (ours, theirs, others, answer, request);
        // Datagrams name the session by a quarter of its number.
        Ok(Visit { session: session.into_inner() / 4, asked, from, to, control })
    }
}

struct Visit {
    session: u64,
    asked: Asked,
    from: RecvStream,
    to: SendStream,
    /// Closing any of these would end everything.
    control: (SendStream, RecvStream, Vec<RecvStream>, SendStream, RecvStream),
}

/// Called on the player's own thread. False when they are gone.
fn send(
    connection: &Connection,
    session: u64,
    number: &AtomicU16,
    say: &UnboundedSender<Vec<u8>>,
    message: Vec<u8>,
) -> bool {
    let mut head = Vec::new();
    if let Ok(session) = web_transport_proto::VarInt::from_u64(session) {
        session.encode(&mut head);
    }
    let room = connection.max_datagram_size().and_then(|most| most.checked_sub(head.len()));
    let may_be_lost = ToPlayer::is_update(&message) && !cfg!(fault = "updates_wait_for_each_other");
    let pieces = room.filter(|_| may_be_lost).and_then(|room| {
        // Counted here, so that it goes up by one for each message in pieces.
        split(number.fetch_add(1, Ordering::Relaxed), &message, room)
    });
    let Some(pieces) = pieces else { return say.send(message).is_ok() };
    for piece in pieces {
        let datagram = [&head[..], &piece[..]].concat();
        if let Err(quinn::SendDatagramError::ConnectionLost(_)) = connection.send_datagram(datagram.into()) {
            return false;
        }
    }
    true
}

/// One message from the stream: its length, then what it says.
async fn hear(from: &mut RecvStream) -> Fallible<Vec<u8>> {
    let mut length = [0; 4];
    from.read_exact(&mut length).await?;
    let length = u32::from_le_bytes(length) as usize;
    if length > MOST_BYTES {
        return Err("the message is too long".into());
    }
    let mut message = vec![0; length];
    from.read_exact(&mut message).await?;
    Ok(message)
}

async fn write(mut to: SendStream, mut said: UnboundedReceiver<Vec<u8>>) -> Fallible<()> {
    while let Some(message) = said.recv().await {
        to.write_all(&(message.len() as u32).to_le_bytes()).await?;
        to.write_all(&message).await?;
    }
    to.finish()?;
    let _ = to.stopped().await;
    Ok(())
}

/// Until the player goes, or the world has no use for them.
async fn read(connection: &Connection, session: u64, from: &mut RecvStream, to: SyncSender<Vec<u8>>) {
    // Someone who sends more than the server can read loses some of it, as with any network.
    let give = |message| !matches!(to.try_send(message), Err(TrySendError::Disconnected(_)));
    let datagrams = async {
        while let Ok(datagram) = connection.read_datagram().await {
            let mut rest = &datagram[..];
            let of = web_transport_proto::VarInt::decode(&mut rest).map(|of| of.into_inner());
            if of.is_ok_and(|of| of == session) && FromPlayer::may_be_lost(rest) && !give(rest.to_vec()) {
                break;
            }
        }
    };
    let messages = async {
        while let Ok(message) = hear(from).await {
            if !give(message) {
                break;
            }
        }
    };
    tokio::select! {
        () = datagrams => {}
        () = messages => {}
    }
}

/// Our certificate, and when we got it.
struct Proof {
    config: ServerConfig,
    print: Option<String>,
    since: SystemTime,
}

impl Proof {
    fn of(quick: &Quick, address: SocketAddr) -> Fallible<Self> {
        let (chain, key, print) = match &quick.certificate {
            Some((chain, key)) => {
                let wrong =
                    |path: &PathBuf, error: &dyn std::fmt::Display| format!("{}: {error}", path.display());
                let all =
                    CertificateDer::pem_file_iter(chain).and_then(Iterator::collect::<Result<Vec<_>, _>>);
                let all = all.map_err(|error| wrong(chain, &error))?;
                (all, PrivateKeyDer::from_pem_file(key).map_err(|error| wrong(key, &error))?, None)
            }
            None => {
                let (certificate, key) = make(address)?;
                let print = ring::digest::digest(&ring::digest::SHA256, &certificate);
                let print = print.as_ref().iter().map(|byte| format!("{byte:02x}")).collect();
                (vec![certificate], key, Some(print))
            }
        };
        // It has no keys yet that would withstand a quantum computer. The other choice, `aws-lc-rs`, does, but is a large
        // library in C.
        #[allow(deprecated)]
        let ring = Arc::new(quinn::rustls::crypto::ring::default_provider());
        let mut tls = quinn::rustls::ServerConfig::builder_with_provider(ring)
            .with_protocol_versions(&[&quinn::rustls::version::TLS13])?
            .with_no_client_auth()
            .with_single_cert(chain, key)?;
        tls.alpn_protocols = vec![b"h3".to_vec()];
        let mut config = ServerConfig::with_crypto(Arc::new(QuicServerConfig::try_from(tls)?));
        let mut transport = TransportConfig::default();
        transport
            .max_concurrent_bidi_streams(VarInt::from_u32(4))
            .max_concurrent_uni_streams(VarInt::from_u32(8))
            .stream_receive_window(VarInt::from_u32(2 * MOST_BYTES as u32))
            .receive_window(VarInt::from_u32(4 * MOST_BYTES as u32))
            .datagram_receive_buffer_size(Some(MOST_BYTES))
            .datagram_send_buffer_size(MOST_WAITING)
            .keep_alive_interval(Some(Duration::from_secs(5)))
            .max_idle_timeout(Some(Duration::from_secs(20).try_into()?));
        config.transport_config(Arc::new(transport));
        Ok(Self { config, print, since: SystemTime::now() })
    }

    /// Whether there is a newer file, or it is time to make another one.
    fn is_old(&self, quick: &Quick) -> bool {
        match &quick.certificate {
            Some((chain, _)) => {
                std::fs::metadata(chain).and_then(|file| file.modified()).is_ok_and(|when| when > self.since)
            }
            None => self.since.elapsed().is_ok_and(|age| age > MADE_LASTS),
        }
    }
}

/// One of our own, for 13 days. A page takes it because we tell it the fingerprint.
fn make(address: SocketAddr) -> Fallible<(CertificateDer<'static>, PrivateKeyDer<'static>)> {
    let mut wish = rcgen::CertificateParams::new(vec!["localhost".to_owned(), address.ip().to_string()])?;
    let now = time::OffsetDateTime::now_utc();
    // The clocks of others may be a little behind ours.
    (wish.not_before, wish.not_after) = (now - time::Duration::hours(1), now + time::Duration::days(13));
    let key = rcgen::KeyPair::generate()?;
    let certificate = wish.self_signed(&key)?;
    Ok((certificate.into(), PrivateKeyDer::try_from(key.serialize_der())?))
}
