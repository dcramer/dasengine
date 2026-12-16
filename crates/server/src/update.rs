//! Puts a new version of the server in place while people play. The running server starts the program again, which may be
//! another version by now, and gives it the open port. Connections wait there in the meantime, so nobody is refused.
//!
//! If the new version does not manage to start, the running one goes on as if nothing had happened.

use crate::stop;
use std::{
    io::{Read, Write},
    net::{Ipv4Addr, TcpListener, TcpStream},
    process::{Child, Command},
    time::{Duration, Instant},
};

/// The new program finds here whom to tell that it is ready.
const FROM: &str = "DAS_UPDATE_FROM";
/// Loading a large world takes a while.
const PATIENCE: Duration = Duration::from_secs(120);

/// The port that the version before us gave us.
#[cfg(unix)]
pub(crate) fn inherited() -> Option<TcpListener> {
    use std::os::fd::AsFd;
    std::env::var_os(FROM)?;
    let port = std::io::stdin().as_fd().try_clone_to_owned().ok()?;
    Some(TcpListener::from(port))
}

#[cfg(not(unix))]
pub(crate) fn inherited() -> Option<TcpListener> {
    None
}

/// Tells the version before us that people can come.
pub(crate) fn say_ready() {
    let Ok(from) = std::env::var(FROM) else { return };
    let told = from.split_once(' ').ok_or("it is damaged".to_owned()).and_then(|(address, word)| {
        let stream = TcpStream::connect(address);
        stream.and_then(|mut stream| stream.write_all(word.as_bytes())).map_err(|error| error.to_string())
    });
    if let Err(problem) = told {
        eprintln!("PROBLEM: the version before this one does not know that we are ready: {problem}");
    }
}

/// Starts the program again and waits until it is ready. The error says why it is not, and then it no longer runs.
#[cfg(unix)]
pub(crate) fn hand_over(port: &TcpListener, word: u64) -> Result<Child, String> {
    use std::{os::fd::OwnedFd, process::Stdio};
    let problem = |error: std::io::Error| format!("the new version cannot start: {error}");
    let ready = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).map_err(problem)?;
    ready.set_nonblocking(true).map_err(problem)?;
    let word = format!("{word:016x}");
    let from = format!("{} {word}", ready.local_addr().map_err(problem)?);
    let mut words = std::env::args_os();
    let mut child = Command::new(words.next().ok_or("nobody knows the name of this program")?)
        .args(words)
        .env(FROM, from)
        .stdin(Stdio::from(OwnedFd::from(port.try_clone().map_err(problem)?)))
        .spawn()
        .map_err(problem)?;
    let start = Instant::now();
    let why = loop {
        // Other programs could reach this too, so whoever calls has to know the word.
        if let Ok((mut stream, _)) = ready.accept() {
            let mut said = [0; 16];
            let in_time = stream.set_nonblocking(false).is_ok()
                && stream.set_read_timeout(Some(Duration::from_secs(2))).is_ok();
            if in_time && stream.read_exact(&mut said).is_ok() && said == word.as_bytes() {
                return Ok(child);
            }
        }
        if let Ok(Some(status)) = child.try_wait() {
            break format!("it ended at once, with {status}");
        }
        if stop::is_wanted() {
            break "somebody stopped the server meanwhile".to_owned();
        }
        if start.elapsed() > PATIENCE {
            break format!("it was not ready after {} seconds", PATIENCE.as_secs());
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    let _ = child.kill();
    let _ = child.wait();
    Err(format!("the new version did not start, and the old one goes on: {why}"))
}

#[cfg(not(unix))]
pub(crate) fn hand_over(_: &TcpListener, _: u64) -> Result<Child, String> {
    Err("updating while people play works only on Linux and other Unix systems. Stop the server and start it again".to_owned())
}

/// Lives on beside the new version until that ends, because whoever started us watches this program and not that one.
pub(crate) fn follow(mut child: Child) -> Result<(), String> {
    let mut told = false;
    loop {
        match child.try_wait() {
            Ok(Some(status)) if status.success() => return Ok(()),
            Ok(Some(status)) => return Err(format!("the server ended with {status}")),
            Ok(None) => {}
            Err(error) => return Err(error.to_string()),
        }
        if stop::update_is_wanted() {
            stop::pass_on(&child, stop::UPDATE);
        }
        if stop::is_wanted() && !std::mem::replace(&mut told, true) {
            stop::pass_on(&child, stop::TERMINATE);
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}
