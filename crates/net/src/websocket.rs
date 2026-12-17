//! The server's side of a WebSocket (RFC 6455): just enough for a browser, with limits.
//! It is the fallback for browsers and networks without WebTransport, which `das_server` offers beside it.

use std::io::{self, Read, Write};

/// The most a browser may send in one message.
pub const MOST_BYTES: usize = 64 * 1024;

fn bad(problem: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, problem)
}

/// The answer to a browser's `Sec-WebSocket-Key`, which proves that we speak WebSocket.
pub fn accept_key(key: &str) -> String {
    base64(&sha1(format!("{key}258EAFA5-E914-47DA-95CA-C5AB0DC85B11").as_bytes()))
}

/// SHA-1 is long broken for signatures. The standard asks for it here only as a handshake.
pub(crate) fn sha1(input: &[u8]) -> [u8; 20] {
    let mut state = [0x6745_2301_u32, 0xEFCD_AB89, 0x98BA_DCFE, 0x1032_5476, 0xC3D2_E1F0];
    let mut data = input.to_vec();
    data.push(0x80);
    // Leave 8 bytes at the end of the last block for the length.
    data.resize((data.len() + 8).next_multiple_of(64), 0);
    let end = data.len();
    data[end - 8..].copy_from_slice(&(input.len() as u64 * 8).to_be_bytes());
    for block in data.chunks(64) {
        let mut w = [0_u32; 80];
        for (word, bytes) in w.iter_mut().zip(block.chunks(4)) {
            *word = u32::from_be_bytes(bytes.try_into().expect("4 bytes"));
        }
        for i in 16..80 {
            w[i] = (w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1);
        }
        let [mut a, mut b, mut c, mut d, mut e] = state;
        for (i, word) in w.iter().enumerate() {
            let (f, k) = match i / 20 {
                0 => ((b & c) | (!b & d), 0x5A82_7999),
                1 => (b ^ c ^ d, 0x6ED9_EBA1),
                2 => ((b & c) | (b & d) | (c & d), 0x8F1B_BCDC),
                _ => (b ^ c ^ d, 0xCA62_C1D6_u32),
            };
            let next = a.rotate_left(5).wrapping_add(f).wrapping_add(e).wrapping_add(k).wrapping_add(*word);
            (e, d, c, b, a) = (d, c, b.rotate_left(30), a, next);
        }
        for (sum, part) in state.iter_mut().zip([a, b, c, d, e]) {
            *sum = sum.wrapping_add(part);
        }
    }
    let mut out = [0; 20];
    for (slot, word) in out.chunks_mut(4).zip(state) {
        slot.copy_from_slice(&word.to_be_bytes());
    }
    out
}

fn base64(bytes: &[u8]) -> String {
    const LETTERS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for chunk in bytes.chunks(3) {
        let word =
            chunk.iter().fold(0_u32, |word, byte| word << 8 | u32::from(*byte)) << (8 * (3 - chunk.len()));
        for i in 0..4 {
            let letter = LETTERS[(word >> (18 - 6 * i) & 63) as usize] as char;
            out.push(if i <= chunk.len() { letter } else { '=' });
        }
    }
    out
}

/// One complete message. `None` when the browser says goodbye. Answers pings itself.
pub fn read(stream: &mut (impl Read + Write)) -> io::Result<Option<Vec<u8>>> {
    let mut message = Vec::new();
    loop {
        let mut head = [0; 2];
        stream.read_exact(&mut head)?;
        let (last, kind) = (head[0] & 0x80 != 0, head[0] & 0x0F);
        if head[1] & 0x80 == 0 {
            return Err(bad("a browser must scramble what it sends"));
        }
        let length = match head[1] & 0x7F {
            126 => {
                let mut long = [0; 2];
                stream.read_exact(&mut long)?;
                usize::from(u16::from_be_bytes(long))
            }
            127 => {
                let mut long = [0; 8];
                stream.read_exact(&mut long)?;
                usize::try_from(u64::from_be_bytes(long)).unwrap_or(usize::MAX)
            }
            short => usize::from(short),
        };
        if length > MOST_BYTES || message.len() + length > MOST_BYTES {
            return Err(bad("the message is too long"));
        }
        let mut mask = [0; 4];
        stream.read_exact(&mut mask)?;
        let mut body = vec![0; length];
        stream.read_exact(&mut body)?;
        body.iter_mut().zip(mask.iter().cycle()).for_each(|(byte, mask)| *byte ^= mask);
        match kind {
            0..=2 => {
                message.extend(body);
                if last {
                    return Ok(Some(message));
                }
            }
            8 => return Ok(None),
            9 => write_kind(stream, 10, &body)?,
            10 => {}
            _ => return Err(bad("the message is of an unknown kind")),
        }
    }
}

/// Sends one binary message.
pub fn write(stream: &mut impl Write, bytes: &[u8]) -> io::Result<()> {
    write_kind(stream, 2, bytes)
}

fn write_kind(stream: &mut impl Write, kind: u8, bytes: &[u8]) -> io::Result<()> {
    let mut frame = Vec::with_capacity(bytes.len() + 10);
    frame.push(0x80 | kind);
    match bytes.len() {
        length @ 0..=125 => frame.push(length as u8),
        length @ 126..=65_535 => {
            frame.push(126);
            frame.extend((length as u16).to_be_bytes());
        }
        length => {
            frame.push(127);
            frame.extend((length as u64).to_be_bytes());
        }
    }
    frame.extend(bytes);
    stream.write_all(&frame)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn known_answers() {
        // From RFC 3174 and RFC 6455.
        let hex = |text: &str| sha1(text.as_bytes()).iter().map(|b| format!("{b:02x}")).collect::<String>();
        assert_eq!(hex("abc"), "a9993e364706816aba3e25717850c26c9cd0d89d");
        assert_eq!(
            hex("abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"),
            "84983e441c3bd26ebaae4aa1f95129e5e54670f1"
        );
        assert_eq!(hex(&"a".repeat(64)), "0098ba824b5c16427bd7a1122a5a442a25ec644d");
        assert_eq!(accept_key("dGhlIHNhbXBsZSBub25jZQ=="), "s3pPLMBiTxaQ9kYGzzhZRbK+xOo=");
    }

    fn from_browser(kind: u8, last: bool, body: &[u8]) -> Vec<u8> {
        let mask = [7, 99, 200, 1];
        let mut frame = vec![if last { 0x80 | kind } else { kind }, 0x80 | 126];
        frame.extend((body.len() as u16).to_be_bytes());
        frame.extend(mask);
        frame.extend(body.iter().zip(mask.iter().cycle()).map(|(b, m)| b ^ m));
        frame
    }

    #[test]
    fn messages_arrive_whole() {
        let mut bytes = from_browser(2, false, b"hello ");
        bytes.extend(from_browser(0, true, b"world"));
        bytes.extend(from_browser(8, true, b""));
        let mut stream = Cursor::new(bytes);
        assert_eq!(read(&mut stream).unwrap().unwrap(), b"hello world");
        assert_eq!(read(&mut stream).unwrap(), None);
    }

    #[test]
    fn hostile_frames_are_refused() {
        assert!(read(&mut Cursor::new(vec![0x82, 0x05, 1, 2, 3, 4, 5])).is_err());
        let mut huge = vec![0x82, 0xFF];
        huge.extend(u64::MAX.to_be_bytes());
        assert!(read(&mut Cursor::new(huge)).unwrap_err().to_string().contains("too long"));
        let mut random = das_math::Random::new(3);
        for _ in 0..20_000 {
            let bytes: Vec<u8> = (0..random.below(40)).map(|_| random.next_u64() as u8).collect();
            let _ = read(&mut Cursor::new(bytes));
        }
    }
}
