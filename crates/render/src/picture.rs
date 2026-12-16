//! Pictures as files, for tests and for agents to look at.

use std::{
    future::Future,
    pin::pin,
    task::{Context, Poll, Waker},
};

/// Red, green, blue and opacity, a byte each, from the top left.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Picture {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

impl Picture {
    pub fn pixel(&self, x: u32, y: u32) -> [u8; 3] {
        let at = (y * self.width + x) as usize * 4;
        [self.pixels[at], self.pixels[at + 1], self.pixels[at + 2]]
    }

    /// Four pictures of the same size as one: two above, two below.
    pub fn sheet(four: &[Self; 4]) -> Self {
        let (width, height) = (four[0].width, four[0].height);
        let row = |picture: &Self, y: u32| {
            let start = (y * width) as usize * 4;
            picture.pixels[start..start + width as usize * 4].to_vec()
        };
        let mut pixels = Vec::with_capacity((width * height) as usize * 16);
        for (left, right) in [(&four[0], &four[1]), (&four[2], &four[3])] {
            for y in 0..height {
                pixels.extend(row(left, y));
                pixels.extend(row(right, y));
            }
        }
        Self { width: width * 2, height: height * 2, pixels }
    }

    /// A PNG file. It is not compressed, which keeps this short and needs no library.
    pub fn to_png(&self) -> Vec<u8> {
        let mut raw = Vec::new();
        for row in self.pixels.chunks(self.width as usize * 4) {
            raw.push(0);
            raw.extend(row);
        }
        let mut data = vec![0x78, 0x01];
        let count = raw.chunks(65_535).len();
        for (i, chunk) in raw.chunks(65_535).enumerate() {
            data.push(u8::from(i + 1 == count));
            data.extend((chunk.len() as u16).to_le_bytes());
            data.extend((!(chunk.len() as u16)).to_le_bytes());
            data.extend(chunk);
        }
        let (mut a, mut b) = (1_u32, 0_u32);
        for byte in &raw {
            a = (a + u32::from(*byte)) % 65_521;
            b = (b + a) % 65_521;
        }
        data.extend((b << 16 | a).to_be_bytes());

        let mut header = Vec::new();
        header.extend(self.width.to_be_bytes());
        header.extend(self.height.to_be_bytes());
        header.extend([8, 6, 0, 0, 0]);
        let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
        for (kind, body) in [(b"IHDR", &header), (b"IDAT", &data), (b"IEND", &Vec::new())] {
            out.extend((body.len() as u32).to_be_bytes());
            let start = out.len();
            out.extend(kind);
            out.extend(body);
            let check = crc(&out[start..]);
            out.extend(check.to_be_bytes());
        }
        out
    }
}

fn crc(bytes: &[u8]) -> u32 {
    !bytes.iter().fold(!0_u32, |sum, byte| {
        (0..8).fold(
            sum ^ u32::from(*byte),
            |sum, _| if sum & 1 == 1 { sum >> 1 ^ 0xEDB8_8320 } else { sum >> 1 },
        )
    })
}

/// Waits for something that finishes by itself. For tools and tests, never for the browser.
pub fn wait<F: Future>(work: F) -> F::Output {
    let mut work = pin!(work);
    let mut context = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(result) = work.as_mut().poll(&mut context) {
            return result;
        }
        std::thread::yield_now();
    }
}
