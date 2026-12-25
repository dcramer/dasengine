//! A slow line between a test browser and its server, because on one computer everything arrives at once.

use std::{
    io::{Read, Write},
    net::{Ipv4Addr, Shutdown, TcpListener, TcpStream},
    sync::{
        Arc, Mutex,
        mpsc::{Receiver, SyncSender, sync_channel},
    },
    thread,
    time::{Duration, Instant},
};

/// So many bytes go on at once.
const CHUNK: usize = 16 << 10;
/// So many chunks may be under way on one connection.
const UNDER_WAY: usize = 256;

/// How slow it is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Slow {
    /// Megabits a second to the browser, for all of its connections together.
    pub megabits: f64,
    /// Milliseconds there and back.
    pub trip: f64,
}

impl Slow {
    /// From the query of a page: `net=50,40` is 50 Mbit/s and 40 ms there and back.
    pub fn from_query(query: &str) -> Result<Option<Self>, String> {
        let Some(text) = query.split('&').find_map(|part| part.strip_prefix("net=")) else { return Ok(None) };
        let numbers =
            text.split_once(',').and_then(|(rate, trip)| Some((rate.parse().ok()?, trip.parse().ok()?)));
        numbers
            .filter(|(rate, trip)| (0.1..=10_000.0).contains(rate) && (0.0..=5000.0).contains(trip))
            .map(|(megabits, trip)| Some(Self { megabits, trip }))
            .ok_or_else(|| format!("net={text} should be megabits a second and milliseconds there and back, such as net=50,40"))
    }

    /// Listens on another port, and hands everything on to this one. Returns the new port.
    pub fn stand_before(self, port: u16) -> Result<u16, String> {
        let explain = |error: std::io::Error| format!("the slow line does not work: {error}");
        let door = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).map_err(explain)?;
        let own = door.local_addr().map_err(explain)?.port();
        let (down, up) = (Arc::new(Mutex::new(Instant::now())), Duration::from_secs_f64(self.trip / 2000.0));
        thread::spawn(move || {
            for page in door.incoming().flatten() {
                let Ok(server) = TcpStream::connect((Ipv4Addr::LOCALHOST, port)) else { continue };
                let _ = (page.set_nodelay(true), server.set_nodelay(true));
                let (Ok(from_page), Ok(from_server)) = (page.try_clone(), server.try_clone()) else {
                    continue;
                };
                carry(from_page, server, None, up);
                carry(from_server, page, Some((down.clone(), self.megabits * 1e6 / 8.0)), up);
            }
        });
        Ok(own)
    }
}

/// When the line is free again, and how many bytes go through it in a second.
type Line = (Arc<Mutex<Instant>>, f64);

fn carry(mut from: TcpStream, mut to: TcpStream, line: Option<Line>, takes: Duration) {
    let (give, take): (SyncSender<(Instant, Vec<u8>)>, Receiver<_>) = sync_channel(UNDER_WAY);
    thread::spawn(move || {
        let mut chunk = vec![0; CHUNK];
        while let Ok(count @ 1..) = from.read(&mut chunk) {
            let mut through = Instant::now();
            if let Some((free, rate)) = &line
                && let Ok(mut free) = free.lock()
            {
                through = through.max(*free) + Duration::from_secs_f64(count as f64 / rate);
                *free = through;
            }
            if give.send((through + takes, chunk[..count].to_vec())).is_err() {
                break;
            }
        }
    });
    thread::spawn(move || {
        for (when, bytes) in take {
            thread::sleep(when.saturating_duration_since(Instant::now()));
            if to.write_all(&bytes).is_err() {
                break;
            }
        }
        let _ = to.shutdown(Shutdown::Both);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_slow_line_is_as_slow_as_it_says_and_loses_nothing() {
        let server = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let port = server.local_addr().unwrap().port();
        let bytes: Vec<u8> = (0..500_000_u32).map(|i| (i % 253) as u8).collect();
        let sent = bytes.clone();
        thread::spawn(move || {
            for mut visitor in server.incoming().flatten() {
                let _ = visitor.read(&mut [0; 8]);
                visitor.write_all(&sent).unwrap();
            }
        });
        // Two connections share 8 megabytes a second, so a megabyte takes an eighth of one.
        let slow = Slow::from_query("look=night&net=64,100").unwrap().unwrap();
        assert_eq!(slow, Slow { megabits: 64.0, trip: 100.0 });
        let door = slow.stand_before(port).unwrap();
        let start = Instant::now();
        let visit = || {
            let mut line = TcpStream::connect((Ipv4Addr::LOCALHOST, door)).unwrap();
            line.write_all(b"hello").unwrap();
            let mut found = Vec::new();
            line.read_to_end(&mut found).unwrap();
            found
        };
        let (a, b) = thread::scope(|scope| {
            let (a, b) = (scope.spawn(visit), scope.spawn(visit));
            (a.join().unwrap(), b.join().unwrap())
        });
        let took = start.elapsed().as_secs_f64();
        assert!(a == bytes && b == bytes);
        assert!((0.22..0.6).contains(&took), "{took:.3} s");
        assert_eq!(Slow::from_query("look=night"), Ok(None));
        assert!(Slow::from_query("net=fast").unwrap_err().contains("net=50,40"));
    }
}
