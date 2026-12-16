use std::{
    cell::Cell,
    sync::mpsc::{Receiver, SyncSender, TryRecvError, sync_channel},
};

/// Messages a slow browser may have waiting. After that new ones are dropped, as a network would.
const MOST_WAITING: usize = 64;

/// The server's end of a connection to one player, whatever carries it.
pub struct Link {
    from: Receiver<Vec<u8>>,
    to: SyncSender<Vec<u8>>,
    /// Messages and bytes that went out since somebody last asked.
    sent: Cell<(u64, u64)>,
}

/// The network's end of a [`Link`].
pub struct OtherEnd {
    /// What the server wants to send.
    pub from: Receiver<Vec<u8>>,
    /// What the browser sent.
    pub to: SyncSender<Vec<u8>>,
}

pub fn link() -> (Link, OtherEnd) {
    let (to_server, from_browser) = sync_channel(MOST_WAITING * 4);
    let (to_browser, from_server) = sync_channel(MOST_WAITING);
    (
        Link { from: from_browser, to: to_browser, sent: Cell::default() },
        OtherEnd { from: from_server, to: to_server },
    )
}

impl Link {
    /// `None` when there is nothing more for now, and an error when the player is gone.
    #[allow(clippy::result_unit_err)] // There is nothing to say about someone who left.
    pub fn next(&self) -> Result<Option<Vec<u8>>, ()> {
        match self.from.try_recv() {
            Ok(message) => Ok(Some(message)),
            Err(TryRecvError::Empty) => Ok(None),
            Err(TryRecvError::Disconnected) => Err(()),
        }
    }

    /// False if it was dropped.
    pub fn send(&self, message: Vec<u8>) -> bool {
        let bytes = message.len() as u64;
        let went = self.to.try_send(message).is_ok();
        if went || cfg!(fault = "the_bill_counts_what_was_dropped") {
            let (messages, before) = self.sent.get();
            self.sent.set((messages + 1, before + bytes));
        }
        went
    }

    /// Messages and bytes that went out since the last time this was asked.
    pub(crate) fn take_sent(&self) -> (u64, u64) {
        self.sent.take()
    }
}

#[test]
fn only_what_went_out_is_on_the_bill() {
    let (server, browser) = link();
    let went = (0..100).filter(|_| server.send(vec![0; 10])).count();
    assert_eq!(went, MOST_WAITING, "the rest was dropped");
    assert_eq!(server.take_sent(), (went as u64, went as u64 * 10));
    assert_eq!(browser.from.try_iter().count(), went);
    assert_eq!(server.take_sent(), (0, 0), "nothing is counted twice");
}
