//! How two servers talk: a parcel in a request, and what became of it in the answer. Whoever asks shows a secret that both
//! know. What is sent is not encrypted, so the way between them has to be a private network.

use crate::travel::Answer;
use das_entity::{Entity, Reader};
use das_net::name_of;
use std::{
    io::{BufRead, BufReader, Read, Write},
    net::{TcpStream, ToSocketAddrs},
    time::Duration,
};

/// Changes when parcels do.
const VERSION: u8 = 2;
/// A ship of ten thousand parts takes about a megabyte.
pub(crate) const MOST_BYTES: usize = 64 << 20;

/// Another server that runs a part of the same world.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Neighbour {
    pub name: u64,
    /// Where this server reaches it, such as `10.0.0.2:7000`.
    pub address: String,
    /// Where a player's browser reaches it, such as `vega.example.com`.
    pub public: String,
}

impl Neighbour {
    /// From `vega=10.0.0.2:7000,vega.example.com`. Without the second address it is the same for both.
    pub fn parse(words: &str) -> Result<Self, String> {
        let example = "write it like vega=10.0.0.2:7000,vega.example.com";
        let (name, rest) =
            words.split_once('=').ok_or_else(|| format!("\"{words}\" is no neighbour: {example}"))?;
        let (address, public) = rest.split_once(',').unwrap_or((rest, rest));
        let plain = |word: &str| !word.is_empty() && !word.contains([' ', '/', ',']);
        if !plain(address) || !plain(public) || !address.contains(':') {
            return Err(format!("\"{words}\" has no useful address: {example}"));
        }
        Ok(Self { name: name_of(name)?, address: address.to_owned(), public: public.to_owned() })
    }
}

/// What goes from one server to another.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Parcel {
    pub number: u32,
    pub kind: u32,
    /// The tick when it was put out. Only its sender cares.
    pub since: u32,
    /// What shows that somebody is one of those in it.
    pub tickets: Vec<(Entity, String)>,
    pub bytes: Vec<u8>,
}

/// A parcel as it is sent, with the name of the sender. Without one it only asks whether anybody is there.
pub(crate) fn to_bytes(from: u64, parcel: Option<&Parcel>) -> Vec<u8> {
    let mut out = vec![VERSION];
    out.extend(from.to_le_bytes());
    let Some(parcel) = parcel else { return out };
    out.extend(parcel.number.to_le_bytes());
    out.extend(parcel.kind.to_le_bytes());
    out.extend((parcel.tickets.len() as u32).to_le_bytes());
    for (who, ticket) in &parcel.tickets {
        out.extend(who.to_bits().to_le_bytes());
        out.extend((ticket.len() as u16).to_le_bytes());
        out.extend(ticket.bytes());
    }
    out.extend(&parcel.bytes);
    out
}

pub(crate) fn from_bytes(bytes: &[u8]) -> Result<(u64, Option<Parcel>), String> {
    let mut reader = Reader::new(bytes);
    let version = reader.u8()?;
    if version != VERSION {
        return Err(format!("it speaks version {version}, and this server {VERSION}. Update both"));
    }
    let from = reader.u64()?;
    if reader.left() == 0 {
        return Ok((from, None));
    }
    let (number, kind) = (reader.u32()?, reader.u32()?);
    let mut tickets = Vec::new();
    for _ in 0..reader.count(10)? {
        tickets.push((Entity::from_bits(reader.u64()?), reader.text()?.to_owned()));
    }
    let bytes = reader.take(reader.left())?.to_vec();
    Ok((from, Some(Parcel { number, kind, since: 0, tickets, bytes })))
}

pub(crate) fn answer_text(answer: &Answer) -> String {
    match answer {
        Answer::Kept => "kept".to_owned(),
        Answer::Refused { came, why } => format!("refused {came} {why}"),
    }
}

fn read_answer(text: &str) -> Option<Answer> {
    if text == "kept" {
        return Some(Answer::Kept);
    }
    let (came, why) = text.strip_prefix("refused ")?.split_once(' ')?;
    Some(Answer::Refused { came: came.parse().ok()?, why: why.to_owned() })
}

/// Whether two secrets are the same. It takes as long for a nearly right one as for any other.
pub(crate) fn same(a: &str, b: &str) -> bool {
    a.len() == b.len() && a.bytes().zip(b.bytes()).fold(0, |sum, (a, b)| sum | (a ^ b)) == 0
}

/// Why there is no answer.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Silence {
    /// Nobody was there, so nothing was sent.
    NobodyThere,
    /// Perhaps it arrived, and perhaps not.
    Unclear(String),
}

fn ask(address: &str, secret: &str, body: &[u8]) -> Result<String, Silence> {
    let nobody = |_| Silence::NobodyThere;
    let mut found = address.to_socket_addrs().map_err(nobody)?;
    let at = found.next().ok_or(Silence::NobodyThere)?;
    let mut stream = TcpStream::connect_timeout(&at, Duration::from_secs(2)).map_err(nobody)?;
    let mut talk = || -> std::io::Result<String> {
        stream.set_read_timeout(Some(Duration::from_secs(40)))?;
        stream.set_write_timeout(Some(Duration::from_secs(20)))?;
        write!(
            stream,
            "POST /neighbour HTTP/1.1\r\nHost: {address}\r\nX-Das-Neighbour: {secret}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            body.len()
        )?;
        stream.write_all(body)?;
        let mut reader = BufReader::new(&stream);
        let (mut line, mut length, mut good) = (String::new(), 0, false);
        while reader.read_line(&mut line)? > 0 && !line.trim().is_empty() {
            good |= line.starts_with("HTTP/1.1 200");
            if let Some(value) = line.to_ascii_lowercase().strip_prefix("content-length:") {
                length = value.trim().parse().unwrap_or(0);
            }
            line.clear();
        }
        let mut text = String::new();
        reader.take(length).read_to_string(&mut text)?;
        if good { Ok(text) } else { Err(std::io::Error::other(text)) }
    };
    talk().map_err(|why| Silence::Unclear(why.to_string()))
}

/// Brings a parcel to a neighbour.
pub(crate) fn bring(to: &Neighbour, from: u64, secret: &str, parcel: &Parcel) -> Result<Answer, Silence> {
    let text = ask(&to.address, secret, &to_bytes(from, Some(parcel)))?;
    read_answer(&text).ok_or(Silence::Unclear(text))
}

/// Whether a neighbour answers, and how busy it is. The error says why not, if there is more to say than that nobody is there.
pub(crate) fn is_there(to: &Neighbour, from: u64, secret: &str) -> Result<u8, Option<String>> {
    match ask(&to.address, secret, &to_bytes(from, None)) {
        Ok(text) => text.strip_prefix("here ").and_then(|busy| busy.parse().ok()).ok_or(Some(text)),
        Err(Silence::NobodyThere) => Err(None),
        Err(Silence::Unclear(why)) => Err(Some(why)),
    }
}

#[test]
fn parcels_and_answers_come_out_as_they_went_in() {
    let who = Entity::from_bits(1 << 32 | 7);
    let tickets = vec![(who, "abc".to_owned())];
    let parcel = Parcel { number: 3, kind: 1, since: 0, tickets, bytes: vec![1, 2, 3] };
    let bytes = to_bytes(9, Some(&parcel));
    assert_eq!(from_bytes(&bytes), Ok((9, Some(parcel))));
    assert_eq!(from_bytes(&to_bytes(9, None)), Ok((9, None)));
    (1..bytes.len() - 3)
        .filter(|cut| *cut != 9)
        .for_each(|cut| assert!(from_bytes(&bytes[..cut]).is_err(), "{cut}"));
    for answer in [Answer::Kept, Answer::Refused { came: 4, why: "it is full".to_owned() }] {
        assert_eq!(read_answer(&answer_text(&answer)), Some(answer));
    }
    assert!(same("secret", "secret") && !same("secret", "secreT") && !same("", "a"));
    let both = Neighbour::parse("vega=10.0.0.2:7000,vega.example.com").unwrap();
    assert_eq!((both.address.as_str(), both.public.as_str()), ("10.0.0.2:7000", "vega.example.com"));
    for bad in ["vega", "Vega=1:2", "vega=nowhere", "vega=1:2,a/b"] {
        assert!(Neighbour::parse(bad).is_err(), "{bad}");
    }
}
