//! The connection to the server: WebTransport, where a lost packet holds up nothing after it, or a WebSocket where UDP
//! does not get through.

use super::{Fallible, listen, scope};
use das_net::{FromPlayer, Parts};
use js_sys::{Array, Object, Promise, Reflect, Uint8Array};
use std::{
    cell::{Cell, RefCell},
    collections::VecDeque,
    rc::Rc,
};
use wasm_bindgen::{JsCast, prelude::*};
use wasm_bindgen_futures::{JsFuture, spawn_local};
use web_sys::{
    BinaryType, MessageEvent, ReadableStream, ReadableStreamDefaultReader, Response, WebSocket,
    WritableStream, WritableStreamDefaultWriter,
};

#[wasm_bindgen]
extern "C" {
    #[derive(Clone)]
    type WebTransport;
    #[wasm_bindgen(constructor, catch)]
    fn new(address: &str, options: &Object) -> Result<WebTransport, JsValue>;
    #[wasm_bindgen(method, getter)]
    fn ready(this: &WebTransport) -> Promise;
    #[wasm_bindgen(method, getter)]
    fn closed(this: &WebTransport) -> Promise;
    #[wasm_bindgen(method, getter)]
    fn datagrams(this: &WebTransport) -> Both;
    #[wasm_bindgen(method, js_name = createBidirectionalStream)]
    fn create_stream(this: &WebTransport) -> Promise;
    #[wasm_bindgen(method)]
    fn close(this: &WebTransport);

    /// A stream, or all datagrams.
    type Both;
    #[wasm_bindgen(method, getter)]
    fn readable(this: &Both) -> ReadableStream;
    #[wasm_bindgen(method, getter)]
    fn writable(this: &Both) -> WritableStream;
    #[wasm_bindgen(method, getter, js_name = maxDatagramSize)]
    fn most(this: &Both) -> f64;
}

/// Milliseconds after which UDP does not get through.
const PATIENCE: i32 = 2000;

/// What came in, and whether the connection has ended.
#[derive(Clone, Default)]
pub struct Arrived {
    pub messages: Rc<RefCell<VecDeque<Vec<u8>>>>,
    pub lost: Rc<Cell<bool>>,
}

enum Carrier {
    Quick {
        transport: WebTransport,
        datagrams: WritableStreamDefaultWriter,
        stream: WritableStreamDefaultWriter,
        most: usize,
    },
    Socket(WebSocket),
}

/// One connection. It opens by itself.
#[derive(Clone, Default)]
pub struct Pipe {
    carrier: Rc<RefCell<Option<Carrier>>>,
    /// Nobody wants it any more, perhaps before it was open.
    closed: Rc<Cell<bool>>,
    pub arrived: Arrived,
}

/// Where to go, and what to say first.
pub struct Goal {
    pub host: String,
    pub invitation: String,
    /// Which version of the page we are, as `page=…`.
    pub version: String,
    pub hello: Vec<u8>,
}

impl Pipe {
    /// `quick` says whether UDP is worth a try, and is told if it is not.
    pub fn open(goal: Goal, quick: Rc<Cell<bool>>) -> Self {
        let pipe = Self::default();
        let this = pipe.clone();
        spawn_local(async move {
            if quick.get() {
                match this.open_quick(&goal).await {
                    Ok(()) => return,
                    // It is not tried again, so that whoever is behind such a network waits only once.
                    Err(_) => quick.set(false),
                }
            }
            if !this.closed.get() && this.open_socket(&goal).is_err() {
                this.arrived.lost.set(true);
            }
        });
        pipe
    }

    async fn open_quick(&self, goal: &Goal) -> Fallible {
        let nothing = || JsValue::from_str("there is no WebTransport here");
        if !Reflect::has(&scope(), &"WebTransport".into())? {
            return Err(nothing());
        }
        let https = scope().location().protocol();
        let asked = scope().fetch_with_str(&format!("{https}//{}/quick", goal.host));
        let answer: Response = in_time(asked).await?.dyn_into()?;
        let words = in_time(answer.text()?).await?.as_string().filter(|_| answer.ok()).ok_or_else(nothing)?;
        let mut words = words.split(' ');
        let (at, word) =
            words.next().zip(words.next()).filter(|(_, word)| !word.is_empty()).ok_or_else(nothing)?;
        // Without a name of its own it is where the page came from.
        let name = goal.host.rsplit_once(':').map_or(&*goal.host, |(name, _)| name);
        let at = if at.starts_with(':') { format!("{name}{at}") } else { at.to_owned() };
        let options = Object::new();
        if let Some(print) = words.next().filter(|print| print.len() == 64) {
            let bytes: Vec<u8> =
                (0..32).filter_map(|i| u8::from_str_radix(&print[i * 2..i * 2 + 2], 16).ok()).collect();
            let hash = Object::new();
            Reflect::set(&hash, &"algorithm".into(), &"sha-256".into())?;
            Reflect::set(&hash, &"value".into(), &Uint8Array::from(&bytes[..]))?;
            Reflect::set(&options, &"serverCertificateHashes".into(), &Array::of1(&hash))?;
        }
        let address = format!("https://{at}/play?with={}&{}&word={word}", goal.invitation, goal.version);
        let transport = WebTransport::new(&address, &options)?;
        let opened = self.greet(&transport, goal).await;
        if opened.is_err() {
            transport.close();
        }
        opened
    }

    async fn greet(&self, transport: &WebTransport, goal: &Goal) -> Fallible {
        // Whoever only waits for `ready` leaves an error of `closed` that nobody hears.
        let lost = self.arrived.lost.clone();
        let (closed, started) = (transport.closed(), Rc::new(Cell::new(false)));
        let begun = started.clone();
        spawn_local(async move {
            let _ = JsFuture::from(closed).await;
            // Before it began, a WebSocket takes its place.
            if begun.get() {
                lost.set(true);
            }
        });
        in_time(transport.ready()).await?;
        let stream: Both = in_time(transport.create_stream()).await?.unchecked_into();
        if self.closed.get() {
            transport.close();
            return Ok(());
        }
        let datagrams = transport.datagrams();
        let writer = |both: &Both| both.writable().get_writer();
        let carrier = Carrier::Quick {
            transport: transport.clone(),
            datagrams: writer(&datagrams)?,
            stream: writer(&stream)?,
            most: datagrams.most() as usize,
        };
        *self.carrier.borrow_mut() = Some(carrier);
        started.set(true);
        self.send(&goal.hello);
        let (from_stream, from_datagrams) = (reader(&stream)?, reader(&datagrams)?);
        let messages = self.arrived.messages.clone();
        spawn_local(async move {
            let mut waiting: Vec<u8> = Vec::new();
            while let Some(bytes) = next(&from_stream).await {
                waiting.extend(bytes);
                while let Some((length, rest)) = waiting.split_first_chunk::<4>() {
                    let length = u32::from_le_bytes(*length) as usize;
                    if rest.len() < length {
                        break;
                    }
                    messages.borrow_mut().push_back(rest[..length].to_vec());
                    waiting.drain(..4 + length);
                }
            }
        });
        let messages = self.arrived.messages.clone();
        spawn_local(async move {
            let mut parts = Parts::default();
            while let Some(piece) = next(&from_datagrams).await {
                if let Ok(Some(message)) = parts.take(&piece) {
                    messages.borrow_mut().push_back(message);
                }
            }
        });
        Ok(())
    }

    fn open_socket(&self, goal: &Goal) -> Fallible {
        let scheme = if scope().location().protocol() == "https:" { "wss" } else { "ws" };
        let socket = WebSocket::new(&format!(
            "{scheme}://{}/play?with={}&{}",
            goal.host, goal.invitation, goal.version
        ))?;
        socket.set_binary_type(BinaryType::Arraybuffer);
        let (opened, hello) = (socket.clone(), goal.hello.clone());
        listen(&socket, "open", move |_: web_sys::Event| {
            let _ = opened.send_with_u8_array(&hello);
        });
        let messages = self.arrived.messages.clone();
        listen(&socket, "message", move |event: MessageEvent| {
            messages.borrow_mut().push_back(Uint8Array::new(&event.data()).to_vec());
        });
        let lost = self.arrived.lost.clone();
        listen(&socket, "close", move |_: web_sys::Event| lost.set(true));
        *self.carrier.borrow_mut() = Some(Carrier::Socket(socket));
        Ok(())
    }

    pub fn send(&self, message: &[u8]) {
        match &*self.carrier.borrow() {
            Some(Carrier::Socket(socket)) if socket.ready_state() == WebSocket::OPEN => {
                let _ = socket.send_with_u8_array(message);
            }
            Some(Carrier::Quick { datagrams, most, .. })
                if FromPlayer::may_be_lost(message) && message.len() <= *most =>
            {
                give(datagrams, message);
            }
            Some(Carrier::Quick { stream, .. }) => {
                give(stream, &[&(message.len() as u32).to_le_bytes(), message].concat());
            }
            _ => {}
        }
    }

    pub fn close(&self) {
        self.closed.set(true);
        match self.carrier.borrow_mut().take() {
            Some(Carrier::Socket(socket)) => drop(socket.close()),
            Some(Carrier::Quick { transport, .. }) => transport.close(),
            None => {}
        }
    }

    /// For the numbers on the page.
    pub fn name(&self) -> &'static str {
        match &*self.carrier.borrow() {
            Some(Carrier::Quick { .. }) => "WebTransport",
            Some(Carrier::Socket(_)) => "WebSocket",
            None => "nothing yet",
        }
    }
}

/// Without waiting. If it does not arrive, `closed` says so.
fn give(writer: &WritableStreamDefaultWriter, bytes: &[u8]) {
    let written = writer.write_with_chunk(&Uint8Array::from(bytes));
    spawn_local(async move { drop(JsFuture::from(written).await) });
}

fn reader(both: &Both) -> Result<ReadableStreamDefaultReader, JsValue> {
    both.readable().get_reader().dyn_into().map_err(Into::into)
}

/// `None` when it has ended.
async fn next(reader: &ReadableStreamDefaultReader) -> Option<Vec<u8>> {
    let next = JsFuture::from(reader.read()).await.ok()?;
    let bytes = Reflect::get(&next, &"value".into()).ok()?;
    bytes.dyn_into::<Uint8Array>().ok().map(|bytes| bytes.to_vec())
}

/// An error if it takes too long.
async fn in_time(what: Promise) -> Result<JsValue, JsValue> {
    let late = Promise::new(&mut |_, fail| {
        let _ = scope().set_timeout_with_callback_and_timeout_and_arguments_0(&fail, PATIENCE);
    });
    JsFuture::from(Promise::race(&Array::of2(&what, &late))).await
}
