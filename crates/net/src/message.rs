//! The messages between a browser and the server.

use crate::codec::{get_entity, get_varint, put_entity, put_varint};
use das_entity::{Entity, Reader, World};
use das_math::Fingerprint;

/// A browser repeats its last few inputs, so that one lost packet loses nothing. No more than this many.
pub const MOST_INPUTS: usize = 16;

/// Count this up when the bytes of any message mean something else, so that open pages reload.
const FORMAT: u32 = 3;

/// One number that stands for every component's shape and how it is written. If the browser's differs, it runs old code.
pub fn protocol(world: &World) -> u64 {
    let mut print = Fingerprint::new();
    print.add_u32(FORMAT);
    let lists = world.list_kinds().map(|(_, info)| info);
    for info in world.registry().all().map(|(_, info)| info).chain(lists) {
        print.add_bytes(info.name.as_bytes());
        for field in info.fields {
            print.add_bytes(field.name.as_bytes());
            print.add_u32(field.kind as u32);
        }
    }
    print.finish()
}

/// A secret that a browser made up, and that only it and the server know.
pub type Key = [u8; 16];

/// What a browser says. Always wishes, never facts.
#[derive(Clone, Debug, PartialEq)]
pub enum FromPlayer {
    /// The first message. The key says who it is, at every visit. All zeros for a guest.
    Hello { protocol: u64, key: Key },
    /// The newest packet that arrived, and the 32 before it as bits.
    Got { newest: u32, before: u32 },
    /// Inputs for ticks up to `last`, oldest first. What is inside is the game's business.
    Inputs { last: u32, inputs: Vec<Vec<u8>> },
    /// Delete everything that is kept about me, and let me go. Only somebody with the key can say this.
    Forget,
}

/// What the server says.
#[derive(Clone, Debug, PartialEq)]
pub enum ToPlayer {
    Welcome {
        player: Entity,
        tick: u32,
        ticks_per_second: u16,
        /// Which start this is, from [`Viewer::start`](crate::Viewer::start). Updates say the same. They can overtake the
        /// welcome, and what was heard before it is void.
        start: u8,
    },
    /// Read by [`Receiver`](crate::Receiver).
    Update(Vec<u8>),
    /// Each [`Announcement`](crate::Announcement) one after another.
    Event(Vec<u8>),
    /// Why the server will not have this player. For a person to read.
    Refused(String),
    /// The server stops, and will soon be back with the same world. Try again until it is.
    BackSoon,
    /// The page is from another version of the game than the server. It has to load itself again.
    Outdated,
    /// Everything about this player is gone, also from the disk. The page now forgets the key.
    Forgotten,
    /// Whoever opens the page with `?with=` and this comes to the same world.
    Invitation(String),
    /// They are in the world of another server now. Go there, and show the ticket as an invitation.
    Elsewhere { address: String, ticket: String },
}

fn put_bytes(out: &mut Vec<u8>, bytes: &[u8]) {
    put_varint(out, bytes.len() as u64);
    out.extend(bytes);
}

fn get_bytes(reader: &mut Reader, most: usize) -> Result<Vec<u8>, String> {
    let length = get_varint(reader)? as usize;
    if length > most {
        return Err(format!("a part of {length} bytes is over the limit of {most}"));
    }
    Ok(reader.take(length)?.to_vec())
}

impl FromPlayer {
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = Vec::new();
        match self {
            Self::Hello { protocol, key } => {
                out.push(0);
                out.extend(protocol.to_le_bytes());
                out.extend(key);
            }
            Self::Got { newest, before } => {
                out.push(1);
                out.extend(newest.to_le_bytes());
                out.extend(before.to_le_bytes());
            }
            Self::Inputs { last, inputs } => {
                out.push(2);
                out.extend(last.to_le_bytes());
                out.push(inputs.len() as u8);
                inputs.iter().for_each(|input| put_bytes(&mut out, input));
            }
            Self::Forget => out.push(3),
        }
        out
    }

    /// Whether this message is of a kind that comes again and again, so that a lost one does no harm.
    pub fn may_be_lost(bytes: &[u8]) -> bool {
        matches!(bytes.first(), Some(1 | 2))
    }

    /// Reads a message from a browser that may be broken or hostile.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, String> {
        let mut reader = Reader::new(bytes);
        let message = match reader.u8()? {
            0 => Self::Hello {
                protocol: reader.u64()?,
                key: *reader.take(16)?.first_chunk().expect("16 bytes"),
            },
            1 => Self::Got { newest: reader.u32()?, before: reader.u32()? },
            2 => {
                let (last, count) = (reader.u32()?, usize::from(reader.u8()?));
                if count > MOST_INPUTS {
                    return Err(format!("{count} inputs at once is over the limit of {MOST_INPUTS}"));
                }
                let inputs = (0..count).map(|_| get_bytes(&mut reader, 256)).collect::<Result<_, _>>()?;
                Self::Inputs { last, inputs }
            }
            3 => Self::Forget,
            other => return Err(format!("there is no message of kind {other}")),
        };
        if reader.left() > 0 { Err("the message is too long".to_owned()) } else { Ok(message) }
    }
}

impl ToPlayer {
    /// Whether this message is an [`Update`](Self::Update). A lost one does no harm: what was in it is sent again.
    pub fn is_update(bytes: &[u8]) -> bool {
        bytes.first() == Some(&1)
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = Vec::new();
        match self {
            Self::Welcome { player, tick, ticks_per_second, start } => {
                out.push(0);
                put_entity(&mut out, *player);
                out.extend(tick.to_le_bytes());
                out.extend(ticks_per_second.to_le_bytes());
                out.push(*start);
            }
            Self::Update(bytes) => {
                out.push(1);
                out.extend(bytes);
            }
            Self::Event(bytes) => {
                out.push(2);
                out.extend(bytes);
            }
            Self::Refused(why) => {
                out.push(3);
                out.extend(why.bytes());
            }
            Self::BackSoon => out.push(4),
            Self::Outdated => out.push(5),
            Self::Forgotten => out.push(6),
            Self::Invitation(letters) => {
                out.push(7);
                out.extend(letters.bytes());
            }
            Self::Elsewhere { address, ticket } => {
                out.push(8);
                out.extend(format!("{address} {ticket}").bytes());
            }
        }
        out
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, String> {
        let mut reader = Reader::new(bytes);
        Ok(match reader.u8()? {
            0 => {
                let player = get_entity(&mut reader)?;
                Self::Welcome {
                    player,
                    tick: reader.u32()?,
                    ticks_per_second: reader.u16()?,
                    start: reader.u8()?,
                }
            }
            1 => Self::Update(bytes[1..].to_vec()),
            2 => Self::Event(bytes[1..].to_vec()),
            3 => Self::Refused(String::from_utf8_lossy(&bytes[1..]).into_owned()),
            4 => Self::BackSoon,
            5 => Self::Outdated,
            6 => Self::Forgotten,
            7 => Self::Invitation(String::from_utf8_lossy(&bytes[1..]).into_owned()),
            8 => {
                let words = String::from_utf8_lossy(&bytes[1..]);
                let (address, ticket) = words.split_once(' ').ok_or("there is no address")?;
                Self::Elsewhere { address: address.to_owned(), ticket: ticket.to_owned() }
            }
            other => return Err(format!("there is no message of kind {other}")),
        })
    }
}
