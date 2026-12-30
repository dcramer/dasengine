//! People who come in by WebTransport, over a real network of this computer.
#![cfg(feature = "serve")]

mod online;

use das_client::Session;
use das_net::{Parts, ToPlayer};
use das_server::{Quick, Settings, serve};
use online::{Online, Pair, PairRules, open};
use quinn::{Connection, RecvStream, SendStream, crypto::rustls::QuicClientConfig, rustls};
use std::{
    net::{SocketAddr, TcpStream},
    sync::Arc,
    time::Duration,
};
use web_transport_proto::{ConnectRequest, ConnectResponse, VarInt, http::StatusCode};

/// A server with a certificate that this test trusts, and what a page reads about it.
fn server(port: u16) -> (String, rustls::pki_types::CertificateDer<'static>) {
    let folder = std::env::temp_dir().join(format!("das-quick-{port}-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let made = rcgen::generate_simple_self_signed(vec!["localhost".to_owned()]).unwrap();
    let files = (folder.join("chain.pem"), folder.join("key.pem"));
    std::fs::write(&files.0, made.cert.pem()).unwrap();
    std::fs::write(&files.1, made.signing_key.serialize_pem()).unwrap();
    let address = format!("127.0.0.1:{port}");
    let settings = Settings {
        address: address.clone(),
        quick: Some(Quick { address: address.clone(), certificate: Some(files) }),
        files: "nowhere".into(),
        reports: None,
        tools: false,
        names: Vec::new(),
        people: None,
        here: 0,
        neighbours: Vec::new(),
        secret: String::new(),
        keep: None,
        worlds: 1,
        finish: 0.0,
    };
    std::thread::spawn(|| serve::<PairRules>(settings));
    let mut way = String::new();
    for _ in 0..500 {
        std::thread::sleep(Duration::from_millis(20));
        if TcpStream::connect(&address).is_ok() {
            let answer = open(&address, "/quick");
            way = answer.rsplit("\r\n\r\n").next().unwrap_or_default().to_owned();
            if way.contains(&format!(":{port} ")) {
                break;
            }
        }
    }
    (way, made.cert.der().clone())
}

/// What a browser does, as far as a server can see.
struct Page {
    connection: Connection,
    session: u64,
    to: SendStream,
    from: RecvStream,
    _control: (SendStream, RecvStream, SendStream, RecvStream),
    _endpoint: quinn::Endpoint,
}

impl Page {
    /// The error is what the server said instead of yes.
    async fn open(
        port: u16,
        word: &str,
        trust: rustls::pki_types::CertificateDer<'static>,
    ) -> Result<Self, StatusCode> {
        let mut roots = rustls::RootCertStore::empty();
        roots.add(trust).unwrap();
        #[allow(deprecated)]
        let ring = Arc::new(rustls::crypto::ring::default_provider());
        let mut tls = rustls::ClientConfig::builder_with_provider(ring)
            .with_protocol_versions(&[&rustls::version::TLS13])
            .unwrap()
            .with_root_certificates(roots)
            .with_no_client_auth();
        tls.alpn_protocols = vec![b"h3".to_vec()];
        let mut endpoint = quinn::Endpoint::client("127.0.0.1:0".parse().unwrap()).unwrap();
        endpoint.set_default_client_config(quinn::ClientConfig::new(Arc::new(
            QuicClientConfig::try_from(tls).unwrap(),
        )));
        let address: SocketAddr = format!("127.0.0.1:{port}").parse().unwrap();
        let connection = endpoint.connect(address, "localhost").unwrap().await.unwrap();
        let mut settings = web_transport_proto::Settings::default();
        settings.enable_webtransport(1);
        let mut ours = connection.open_uni().await.unwrap();
        settings.write(&mut ours).await.unwrap();
        let mut theirs = connection.accept_uni().await.unwrap();
        assert!(web_transport_proto::Settings::read(&mut theirs).await.unwrap().supports_webtransport() > 0);
        let (mut ask, mut answer) = connection.open_bi().await.unwrap();
        let url = format!("https://localhost:{port}/play?with=&word={word}");
        ConnectRequest::new(url::Url::parse(&url).unwrap()).write(&mut ask).await.unwrap();
        let status = ConnectResponse::read(&mut answer).await.unwrap().status;
        if status != StatusCode::OK {
            return Err(status);
        }
        let session = quinn::VarInt::from(ask.id()).into_inner();
        let (mut to, from) = connection.open_bi().await.unwrap();
        for number in [0x41, session] {
            VarInt::from_u64(number).unwrap().write(&mut to).await.unwrap();
        }
        let _control = (ours, theirs, ask, answer);
        Ok(Self { connection, session: session / 4, to, from, _control, _endpoint: endpoint })
    }

    async fn say(&mut self, message: &[u8]) {
        self.to.write_all(&(message.len() as u32).to_le_bytes()).await.unwrap();
        self.to.write_all(message).await.unwrap();
    }

    fn throw(&self, message: &[u8]) {
        let mut datagram = Vec::new();
        VarInt::from_u64(self.session).unwrap().encode(&mut datagram);
        datagram.extend(message);
        self.connection.send_datagram(datagram.into()).unwrap();
    }

    async fn hear(&mut self) -> Option<Vec<u8>> {
        let mut length = [0; 4];
        self.from.read_exact(&mut length).await.ok()?;
        let mut message = vec![0; u32::from_le_bytes(length) as usize];
        self.from.read_exact(&mut message).await.ok()?;
        Some(message)
    }

    async fn catch(&self) -> Vec<u8> {
        let datagram = self.connection.read_datagram().await.unwrap();
        let mut rest = &datagram[..];
        assert_eq!(VarInt::decode(&mut rest).unwrap().into_inner(), self.session);
        rest.to_vec()
    }
}

fn wait<T>(what: impl Future<Output = T>) -> T {
    let tokio = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
    let limit = async { tokio::time::timeout(Duration::from_secs(20), what).await };
    tokio.block_on(limit).expect("it takes too long")
}

/// The word that a page has to show.
fn word(way: &str) -> &str {
    way.split(' ').nth(1).unwrap_or_default()
}

#[test]
fn news_of_the_world_comes_in_datagrams_and_the_rest_in_order() {
    let (way, trust) = server(17831);
    assert!(
        way.starts_with(":17831 ") && way.ends_with(' '),
        "no fingerprint for a certificate from a file: {way}"
    );
    wait(async {
        let mut page = Page::open(17831, word(&way), trust).await.unwrap();
        let mut session = Session::<Pair>::new();
        session.key = [7; 16];
        page.say(&session.hello()).await;
        while session.me.is_none() {
            let message = page.hear().await.expect("an answer");
            assert!(!ToPlayer::is_update(&message), "it could be late for all that follows");
            session.receive(&message, 0.0).unwrap();
        }
        // The server only goes on if it hears what arrived, and that goes in datagrams too.
        let (mut parts, mut updates) = (Parts::default(), 0);
        while updates < 40 {
            let Some(message) = parts.take(&page.catch().await).unwrap() else { continue };
            assert!(ToPlayer::is_update(&message));
            if let Some(answer) = session.receive(&message, 0.0).unwrap() {
                page.throw(&answer);
            }
            updates += 1;
        }
        assert!(session.world.is_alive(session.me), "they see themselves");
    });
    // Somebody with a WebSocket is in the same world.
    let other = Online::come("127.0.0.1:17831", 8, "");
    assert!(!other.session.me.is_none());
}

#[test]
fn strangers_and_nonsense_are_turned_away() {
    let (way, trust) = server(17832);
    wait(async {
        // Another website cannot read the word.
        let refused = Page::open(17832, "0123456789abcdef", trust.clone()).await.err();
        assert_eq!(refused, Some(StatusCode::FORBIDDEN));
        // A length that nobody should believe.
        let mut page = Page::open(17832, word(&way), trust.clone()).await.unwrap();
        page.to.write_all(&u32::MAX.to_le_bytes()).await.unwrap();
        assert!(page.hear().await.is_none());
        // Something that is no hello.
        let mut page = Page::open(17832, word(&way), trust.clone()).await.unwrap();
        page.say(&[9, 9, 9]).await;
        assert!(page.hear().await.is_none());
        // Datagrams that belong to nothing are left alone.
        let mut page = Page::open(17832, word(&way), trust.clone()).await.unwrap();
        page.say(&Session::<Pair>::new().hello()).await;
        assert!(page.hear().await.is_some());
        page.connection.send_datagram(vec![0xFF].into()).unwrap();
        page.connection.send_datagram(vec![].into()).unwrap();
        page.throw(&[3]);
        for _ in 0..5 {
            page.catch().await;
        }
        // Whoever says something broken has to go, and nobody else notices.
        let mut other = Page::open(17832, word(&way), trust).await.unwrap();
        other.say(&Session::<Pair>::new().hello()).await;
        assert!(other.hear().await.is_some());
        other.throw(&[1]);
        other.connection.closed().await;
        page.catch().await;
    });
}

#[test]
fn what_is_wrong_with_a_certificate_is_said_at_the_start() {
    let quick = Quick {
        address: "127.0.0.1:17834".to_owned(),
        certificate: Some(("nowhere/chain.pem".into(), "nowhere/key.pem".into())),
    };
    let settings = Settings {
        address: "127.0.0.1:17833".to_owned(),
        quick: Some(quick),
        files: "nowhere".into(),
        reports: None,
        tools: false,
        names: Vec::new(),
        people: None,
        here: 0,
        neighbours: Vec::new(),
        secret: String::new(),
        keep: None,
        worlds: 1,
        finish: 0.0,
    };
    let problem = serve::<PairRules>(settings).unwrap_err().to_string();
    assert!(problem.contains("nowhere/chain.pem"), "{problem}");
}
