//! Read-only client for Longshot's control bridge.
//!
//! [`spawn`] starts a supervisor task that connects (with exponential backoff), subscribes to the
//! live game and `map` events, and forwards them as [`BridgeEvent`]s over a bounded channel. It sends
//! only the read-only commands defined in `oj-protocol`.
//!
//! Longshot has renamed its game feed once, so the client asks for each name it knows, then for any
//! the bridge's refusal lists, and failing all of them reads the game from `status` instead.
//!
//! Slow consumers: high-rate samples are dropped (and counted) when the channel is full so
//! the bridge's own writer is never blocked by us; lifecycle events always wait for room.

use std::{
    collections::VecDeque,
    future::Future,
    io,
    pin::Pin,
    sync::{
        atomic::{AtomicU64, Ordering},
        Arc,
    },
    time::Duration,
};

use futures::{SinkExt, StreamExt};
use oj_protocol::{
    decode_line, Command, Event, Game, Incoming, MapChange, Request, Response, Status, Subscribe, FEEDS, MAX_LINE,
    OTHER_EVENTS,
};
use tokio::{
    io::{AsyncRead, AsyncWrite},
    sync::mpsc,
    task::JoinHandle,
    time::{interval, MissedTickBehavior},
};
use tokio_util::codec::{Framed, LinesCodec};

/// Anything we can speak the protocol over.
pub trait Stream: AsyncRead + AsyncWrite + Unpin + Send + 'static {}
impl<T: AsyncRead + AsyncWrite + Unpin + Send + 'static> Stream for T {}

/// Opens one connection to the bridge. Implemented for the real pipe and for test fakes.
pub trait Connector: Send + Sync + 'static {
    fn connect(&self) -> Pin<Box<dyn Future<Output = io::Result<Box<dyn Stream>>> + Send + '_>>;
}

/// Connects to `\\.\pipe\<name>` on Windows, or the Unix socket path on other platforms.
/// Never TCP.
pub struct LocalConnector {
    pub name: String,
}

impl Connector for LocalConnector {
    fn connect(&self) -> Pin<Box<dyn Future<Output = io::Result<Box<dyn Stream>>> + Send + '_>> {
        Box::pin(async move {
            #[cfg(windows)]
            {
                let path = format!(r"\\.\pipe\{}", self.name);
                let c = tokio::net::windows::named_pipe::ClientOptions::new().open(path)?;
                Ok(Box::new(c) as Box<dyn Stream>)
            }
            #[cfg(unix)]
            {
                let c = tokio::net::UnixStream::connect(&self.name).await?;
                Ok(Box::new(c) as Box<dyn Stream>)
            }
        })
    }
}

#[derive(Debug, Clone)]
pub struct Config {
    pub subscribe: Subscribe,
    pub backoff_initial: Duration,
    pub backoff_max: Duration,
    /// Capacity of the event channel handed to the consumer.
    pub channel: usize,
    /// How often to read the game from `status` when no feed can be subscribed to.
    pub poll_every: Duration,
    /// How often to ask where the game's saves are.
    pub saves_every: Duration,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            subscribe: Subscribe::live_default(),
            backoff_initial: Duration::from_millis(500),
            backoff_max: Duration::from_secs(5),
            channel: 256,
            poll_every: Duration::from_millis(500),
            saves_every: Duration::from_secs(15),
        }
    }
}

/// What the consumer sees.
#[derive(Debug, Clone, PartialEq)]
pub enum BridgeEvent {
    /// Connected and subscribed; `Status` is the reply to the initial `status` request.
    Connected(Option<Status>),
    Disconnected,
    Sample {
        frame: u64,
        game: Box<Game>,
    },
    Map(MapChange),
    /// The save folder the running game says it has mounted.
    Saves(String),
    /// A server error reply (for example `unavailable` before the game opens its saves).
    ServerError {
        error: String,
        message: Option<String>,
    },
    /// An event kind this client does not model.
    Other {
        kind: String,
    },
}

/// Counters shared with the consumer.
#[derive(Debug, Default)]
pub struct Stats {
    pub samples_dropped: AtomicU64,
    pub bad_lines: AtomicU64,
    pub connects: AtomicU64,
}

pub struct Handle {
    pub stats: Arc<Stats>,
    task: JoinHandle<()>,
}

impl Handle {
    /// Stop the supervisor.
    pub fn abort(&self) {
        self.task.abort();
    }
}

impl Drop for Handle {
    fn drop(&mut self) {
        self.task.abort();
    }
}

/// Start the supervisor. Returns a handle and the event receiver.
pub fn spawn<C: Connector>(connector: C, config: Config) -> (Handle, mpsc::Receiver<BridgeEvent>) {
    let (tx, rx) = mpsc::channel(config.channel.max(1));
    let stats = Arc::new(Stats::default());
    let task = tokio::spawn(supervise(connector, config, tx, stats.clone()));
    (Handle { stats, task }, rx)
}

async fn supervise<C: Connector>(connector: C, config: Config, tx: mpsc::Sender<BridgeEvent>, stats: Arc<Stats>) {
    let mut delay = config.backoff_initial;
    loop {
        match connector.connect().await {
            Ok(stream) => {
                delay = config.backoff_initial;
                stats.connects.fetch_add(1, Ordering::Relaxed);
                if session(stream, &config, &tx, &stats).await.is_err() {
                    return; // consumer went away
                }
                if tx.send(BridgeEvent::Disconnected).await.is_err() {
                    return;
                }
            }
            Err(e) => tracing::debug!("bridge not reachable: {e}"),
        }
        tokio::time::sleep(delay).await;
        delay = (delay * 2).min(config.backoff_max);
    }
}

/// Request ids: the first `status` is 1; the others count up from here, so a reply says what it answers.
const STATUS_ID: u64 = 1;

/// The feed names to try: those this client knows.
fn known_feeds() -> VecDeque<String> {
    FEEDS.iter().map(|f| (*f).to_string()).collect()
}

/// The event names a refused `subscribe` lists as accepted (`"events: present, state, log, map, game"`) that could be
/// the game feed.
fn offered_feeds(message: &str) -> impl Iterator<Item = &str> {
    message
        .strip_prefix("events:")
        .into_iter()
        .flat_map(|list| list.split(','))
        .map(str::trim)
        .filter(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_alphanumeric() || c == '_'))
        .filter(|n| !OTHER_EVENTS.contains(n))
}

/// What one connection has asked for and is waiting on.
struct Asked {
    next_id: u64,
    /// The subscription waiting for its reply.
    subscribe: Option<u64>,
    feeds: VecDeque<String>,
    tried: Vec<String>,
    /// No feed could be subscribed to: the game is read from `status`.
    polling: bool,
    poll: Option<u64>,
    polled_frame: Option<u64>,
    saves: Option<u64>,
    save_folder: Option<String>,
}

impl Asked {
    fn request(&mut self, cmd: Command) -> (u64, String) {
        self.next_id += 1;
        (self.next_id, Request { id: self.next_id, cmd }.to_line())
    }

    /// The request for the next feed name, or `None` when there is none left and polling takes over.
    fn subscribe_next(&mut self, template: &Subscribe) -> Option<String> {
        let Some(feed) = self.feeds.pop_front() else {
            self.subscribe = None;
            self.polling = true;
            return None;
        };
        let mut wanted = template.clone();
        wanted.events = vec![feed.clone(), "map".into()];
        self.tried.push(feed);
        let (id, line) = self.request(Command::Subscribe(wanted));
        self.subscribe = Some(id);
        Some(line)
    }

    fn refused(&mut self, message: Option<&str>) {
        for name in message.into_iter().flat_map(offered_feeds) {
            if !self.tried.iter().chain(&self.feeds).any(|n| n == name) {
                self.feeds.push_back(name.to_string());
            }
        }
    }
}

/// Run one connection. `Err(())` means the consumer dropped the receiver.
async fn session(
    stream: Box<dyn Stream>,
    config: &Config,
    tx: &mpsc::Sender<BridgeEvent>,
    stats: &Stats,
) -> Result<(), ()> {
    let mut framed = Framed::new(stream, LinesCodec::new_with_max_length(MAX_LINE));
    let mut asked = Asked {
        next_id: STATUS_ID,
        subscribe: None,
        feeds: known_feeds(),
        tried: Vec::new(),
        polling: false,
        poll: None,
        polled_frame: None,
        saves: None,
        save_folder: None,
    };
    let status = Request { id: STATUS_ID, cmd: Command::Status }.to_line();
    for line in [Some(status), asked.subscribe_next(&config.subscribe)].into_iter().flatten() {
        if framed.send(line).await.is_err() {
            return Ok(());
        }
    }
    let mut poll = interval(config.poll_every);
    let mut saves = interval(config.saves_every);
    poll.set_missed_tick_behavior(MissedTickBehavior::Delay);
    saves.set_missed_tick_behavior(MissedTickBehavior::Delay);
    loop {
        let send = tokio::select! {
            // Replies first, so the opening `status` is handled before anything is asked on a timer.
            biased;
            next = framed.next() => {
                let line = match next {
                    None => return Ok(()),
                    Some(Ok(l)) => l,
                    Some(Err(e)) => {
                        // Over-long line or I/O error: resynchronising is not safe, reconnect.
                        tracing::warn!("bridge read error: {e}");
                        stats.bad_lines.fetch_add(1, Ordering::Relaxed);
                        return Ok(());
                    }
                };
                match decode_line(&line) {
                    Ok(Incoming::Response(r)) => reply(r, &mut asked, config, tx).await?,
                    Ok(Incoming::Event(event)) => {
                        forward(event, tx, stats).await?;
                        None
                    }
                    Err(e) => {
                        tracing::debug!("undecodable line: {e}");
                        stats.bad_lines.fetch_add(1, Ordering::Relaxed);
                        None
                    }
                }
            }
            _ = saves.tick(), if asked.saves.is_none() => {
                let (id, line) = asked.request(Command::Saves);
                asked.saves = Some(id);
                Some(line)
            }
            _ = poll.tick(), if asked.polling && asked.poll.is_none() => {
                let (id, line) = asked.request(Command::Status);
                asked.poll = Some(id);
                Some(line)
            }
        };
        if let Some(line) = send {
            if framed.send(line).await.is_err() {
                return Ok(());
            }
        }
    }
}

/// Acts on a reply, and returns a further request to send if it calls for one.
async fn reply(
    r: Response,
    asked: &mut Asked,
    config: &Config,
    tx: &mpsc::Sender<BridgeEvent>,
) -> Result<Option<String>, ()> {
    let id = Some(r.id);
    let event = if r.id == STATUS_ID && r.ok {
        Some(BridgeEvent::Connected(r.as_status()))
    } else if id == asked.subscribe {
        asked.subscribe = None;
        if !r.ok {
            tracing::info!("bridge refused a subscription: {:?}", r.message);
            asked.refused(r.message.as_deref());
            return Ok(asked.subscribe_next(&config.subscribe));
        }
        None
    } else if id == asked.saves {
        asked.saves = None;
        // (refused until the game has opened its saves, and by builds without the command: asked again later)
        let folder = r.body.get("path").and_then(|p| p.as_str()).filter(|_| r.ok).map(str::to_string);
        match folder {
            Some(f) if asked.save_folder.as_ref() != Some(&f) => {
                asked.save_folder = Some(f.clone());
                Some(BridgeEvent::Saves(f))
            }
            _ => None,
        }
    } else if id == asked.poll {
        asked.poll = None;
        // (outside play `status` repeats the last snapshot, which is not a new sample)
        let game = r.as_status().and_then(|s| s.game).filter(|g| asked.polled_frame != Some(g.frame));
        game.map(|g| {
            asked.polled_frame = Some(g.frame);
            BridgeEvent::Sample { frame: g.frame, game: Box::new(g) }
        })
    } else if !r.ok {
        Some(BridgeEvent::ServerError { error: r.error.unwrap_or_else(|| "unknown".into()), message: r.message })
    } else {
        None
    };
    if let Some(event) = event {
        tx.send(event).await.map_err(|_| ())?;
    }
    Ok(None)
}

async fn forward(event: Event, tx: &mpsc::Sender<BridgeEvent>, stats: &Stats) -> Result<(), ()> {
    match event {
        Event::Game { frame, game } => {
            let ev = BridgeEvent::Sample { frame, game: Box::new(game) };
            if let Err(mpsc::error::TrySendError::Full(_)) = tx.try_send(ev) {
                stats.samples_dropped.fetch_add(1, Ordering::Relaxed);
            } else if tx.is_closed() {
                return Err(());
            }
            Ok(())
        }
        Event::Map(m) => tx.send(BridgeEvent::Map(m)).await.map_err(|_| ()),
        Event::Other { kind, .. } => tx.send(BridgeEvent::Other { kind }).await.map_err(|_| ()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_refusal_names_the_feeds_to_try() {
        let offered: Vec<_> = offered_feeds("events: present, state, log, map, world").collect();
        assert_eq!(offered, ["world"]);
        assert_eq!(offered_feeds("every: 1 to 216000 frames").count(), 0);
        assert_eq!(offered_feeds("events: a list (present, state, log, map, game)").count(), 0);
    }
}
