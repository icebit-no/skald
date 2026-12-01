//! The microphones through PulseAudio's protocol, which PipeWire speaks through pipewire-pulse (D-88): the
//! sources by the names the desktop gives them, and a take recorded from the one chosen. Where no server
//! answers, the microphones come from ALSA through cpal.
//!
//! cpal's own PulseAudio host is not used: it sends a take's audio two seconds at a time unless asked for
//! less, waits for the first audio before a stream counts as started, and names every program that uses
//! it `cpal-pulseaudio-<pid>`.

use std::ffi::{CStr, CString};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError, mpsc};
use std::thread;
use std::time::Duration;

use futures_executor::block_on;
use pulseaudio::protocol::{self, PulseError};
use pulseaudio::{Client, ClientError};
use rtrb::Producer;

use crate::capture::CaptureError;
use crate::microphone::{Connected, MicId, Microphone};
use crate::take::push_mono;

/// What a source's id starts with; the rest is the source's name. cpal writes its ids the same way.
const ID_PREFIX: &str = "pulseaudio:";

/// How long the server may take to accept Skald, as long as cpal gives it.
const CONNECT_WITHIN: Duration = Duration::from_secs(2);

/// How much audio each piece the server sends holds. The server sends two seconds at a time unless told.
const PIECE: Duration = Duration::from_millis(20);

/// Skald as the desktop's sound settings show it, and its recording.
const CLIENT_NAME: &CStr = c"Skald";
const APP_ID: &CStr = c"app.icebit.skald";
const STREAM_NAME: &CStr = c"Opptak";

/// The bytes of one sample: the stream asks for 32-bit floats.
const SAMPLE_BYTES: usize = 4;

/// What naming a source needs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Source {
    pub(crate) name: String,
    pub(crate) description: Option<String>,
    /// A monitor records what an output plays.
    pub(crate) monitor: bool,
}

impl From<&protocol::SourceInfo> for Source {
    fn from(info: &protocol::SourceInfo) -> Self {
        Self {
            name: text(&info.name),
            description: info.description.as_deref().map(text),
            monitor: info.monitor_of_sink_index.is_some() || info.monitor_of_sink_name.is_some(),
        }
    }
}

fn text(value: &CStr) -> String {
    value.to_string_lossy().into_owned()
}

/// The microphones among the server's sources, and its default source. A monitor is no microphone, and
/// a source is named by its description, as the desktop's sound settings, `pactl` and `wpctl` name it.
pub(crate) fn connected(sources: &[Source], default_source: Option<&str>) -> Connected {
    let microphones = sources
        .iter()
        .filter(|source| !source.monitor)
        .map(|source| Microphone {
            id: id(&source.name),
            name: source
                .description
                .as_deref()
                .map(str::trim)
                .filter(|description| !description.is_empty())
                .unwrap_or(&source.name)
                .to_owned(),
        })
        .collect();
    Connected {
        microphones,
        default: default_source.map(id),
    }
}

fn id(source_name: &str) -> MicId {
    MicId::new(format!("{ID_PREFIX}{source_name}"))
}

/// The source a microphone's id names, if it is one of the server's.
pub(crate) fn source_name(id: &MicId) -> Option<&str> {
    id.as_str().strip_prefix(ID_PREFIX)
}

/// The microphones connected now, or `None` when no PulseAudio server, nor pipewire-pulse, answers.
pub(crate) fn connected_microphones() -> Option<Result<Connected, CaptureError>> {
    let answer = ASKING.ask(|client| {
        let sources = block_on(client.list_sources())?;
        let server = block_on(client.server_info())?;
        Ok((sources, server))
    })?;
    Some(answer.map(|(sources, server)| {
        let sources: Vec<Source> = sources.iter().map(Source::from).collect();
        let default = server.default_source_name.as_deref().map(text);
        connected(&sources, default.as_deref())
    }))
}

/// The connection the microphones are listed and looked up on.
static ASKING: Kept = Kept::new();

/// The connection takes record on, apart from the one that lists, so a take's audio never holds up a
/// listing.
static RECORDING: Kept = Kept::new();

/// A connection to the server kept while Skald runs, made at its first use. pulseaudio's connection
/// thread notices that its connection was dropped only at its next message, which may never come, so
/// connections are kept rather than made for each listing and take.
struct Kept(Mutex<Option<Client>>);

impl Kept {
    const fn new() -> Self {
        Self(Mutex::new(None))
    }

    /// Asks the server; `None` when no server answers. A connection the server has closed, as when
    /// PipeWire was restarted, fails at once, so the question is asked again on a new one.
    fn ask<T>(
        &self,
        mut question: impl FnMut(&Client) -> Result<T, ClientError>,
    ) -> Option<Result<T, CaptureError>> {
        let answer = match self.put(&mut question)? {
            Err(error) if broke(&error) => self.put(question)?,
            answer => answer,
        };
        Some(answer.map_err(CaptureError::from))
    }

    /// Asks the server once, for a question that cannot be put twice.
    fn ask_once<T>(
        &self,
        question: impl FnOnce(&Client) -> Result<T, ClientError>,
    ) -> Option<Result<T, CaptureError>> {
        Some(self.put(question)?.map_err(CaptureError::from))
    }

    /// Puts the question on the kept connection, made first if there is none, and lets the connection
    /// go if it broke.
    fn put<T>(
        &self,
        question: impl FnOnce(&Client) -> Result<T, ClientError>,
    ) -> Option<Result<T, ClientError>> {
        let client = {
            let mut kept = self.0.lock().unwrap_or_else(PoisonError::into_inner);
            if kept.is_none() {
                *kept = connect();
            }
            kept.clone()?
        };
        let answer = question(&client);
        if answer.as_ref().is_err_and(broke) {
            *self.0.lock().unwrap_or_else(PoisonError::into_inner) = None;
        }
        Some(answer)
    }
}

/// Whether an error means the connection is gone rather than that the server said no.
fn broke(error: &ClientError) -> bool {
    matches!(
        error,
        ClientError::Disconnected
            | ClientError::Io(_)
            | ClientError::Protocol(_)
            | ClientError::UnexpectedSequenceNumber
    )
}

/// A connection to the server, or `None` when none runs or it does not accept Skald within
/// [`CONNECT_WITHIN`]. The handshake blocks without a timeout of its own, so it runs on a thread that is
/// left behind if the server never answers.
fn connect() -> Option<Client> {
    pulseaudio::socket_path_from_env()?;
    let (connected, connection) = mpsc::channel();
    thread::Builder::new()
        .name("skald-audio-connect".into())
        .spawn(move || {
            let _ = connected.send(Client::from_env(CLIENT_NAME));
        })
        .ok()?;
    connection.recv_timeout(CONNECT_WITHIN).ok()?.ok()
}

/// A source found and ready to record from.
pub(crate) struct Opened(protocol::SourceInfo);

impl Opened {
    /// Finds the source the id names.
    pub(crate) fn find(id: &MicId) -> Result<Self, CaptureError> {
        let name = source_name(id)
            .and_then(|name| CString::new(name).ok())
            .ok_or(CaptureError::NotConnected)?;
        let info = ASKING
            .ask(|client| block_on(client.source_info_by_name(name.clone())))
            .ok_or(CaptureError::NotConnected)??;
        Ok(Self(info))
    }

    /// The rate the source's audio arrives at; Skald resamples it, as it does every system's.
    pub(crate) fn sample_rate(&self) -> u32 {
        self.0.sample_spec.sample_rate
    }

    /// Starts recording: each piece is mixed to mono into the ring until `capped` is set.
    pub(crate) fn record(
        self,
        mut ring: Producer<f32>,
        capped: Arc<AtomicBool>,
    ) -> Result<Stream, CaptureError> {
        let Self(info) = self;
        let channels = info.channel_map.num_channels();
        let sample_spec = protocol::SampleSpec {
            format: protocol::SampleFormat::Float32Le,
            channels,
            sample_rate: info.sample_spec.sample_rate,
        };
        let channels = usize::from(channels).max(1);
        let frame_bytes = channels * SAMPLE_BYTES;
        let piece =
            (f64::from(sample_spec.sample_rate) * PIECE.as_secs_f64()) as usize * frame_bytes;
        let mut props = protocol::Props::new();
        props.set(protocol::Prop::MediaName, STREAM_NAME);
        props.set(protocol::Prop::ApplicationId, APP_ID);
        props.set(protocol::Prop::ApplicationIconName, APP_ID);
        let params = protocol::RecordStreamParams {
            sample_spec,
            channel_map: info.channel_map,
            source_index: Some(info.index),
            buffer_attr: protocol::stream::BufferAttr {
                fragment_size: u32::try_from(piece).unwrap_or(u32::MAX),
                ..Default::default()
            },
            flags: protocol::stream::StreamFlags {
                // Pieces of the size asked for, rather than the server's two seconds.
                adjust_latency: true,
                ..Default::default()
            },
            props,
            ..Default::default()
        };

        let mut frames = Frames::new(frame_bytes);
        let on_audio = move |bytes: &[u8]| {
            if !capped.load(Ordering::Relaxed) {
                push_mono(frames.push(bytes), channels, &mut ring);
            }
        };
        // Making the stream takes the callback, so it cannot be asked for twice. A question first
        // makes sure the kept connection is one the server still has.
        RECORDING
            .ask(|client| block_on(client.server_info()))
            .ok_or(CaptureError::NotConnected)??;
        let stream = RECORDING
            .ask_once(|client| block_on(client.create_record_stream(params, on_audio)))
            .ok_or(CaptureError::NotConnected)??;
        Ok(Stream(stream))
    }
}

/// A take's stream from a source. It runs from the moment it is made; dropping it closes the source.
pub(crate) struct Stream(#[allow(dead_code)] pulseaudio::RecordStream);

/// Turns the stream's bytes into samples, keeping a frame cut between two pieces for the next.
struct Frames {
    frame_bytes: usize,
    pending: Vec<u8>,
    samples: Vec<f32>,
}

impl Frames {
    fn new(frame_bytes: usize) -> Self {
        Self {
            frame_bytes,
            pending: Vec::new(),
            samples: Vec::new(),
        }
    }

    /// The whole frames received so far, interleaved.
    fn push(&mut self, bytes: &[u8]) -> &[f32] {
        self.pending.extend_from_slice(bytes);
        let whole = self.pending.len() / self.frame_bytes * self.frame_bytes;
        self.samples.clear();
        self.samples.extend(
            self.pending[..whole]
                .as_chunks::<SAMPLE_BYTES>()
                .0
                .iter()
                .map(|&sample| f32::from_le_bytes(sample)),
        );
        self.pending.drain(..whole);
        &self.samples
    }
}

impl From<ClientError> for CaptureError {
    fn from(error: ClientError) -> Self {
        match error {
            ClientError::ServerError(PulseError::NoEntity) => Self::NotConnected,
            ClientError::ServerError(PulseError::AccessDenied) => Self::PermissionDenied,
            ClientError::ServerError(PulseError::Busy) => Self::Busy,
            other => Self::System(other.to_string()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::choose;

    /// The sources `pactl list sources` showed on an iMac18,3 under Omarchy with PipeWire 1.6.9, as the
    /// server sent them; its default source was the built-in microphone.
    fn imac() -> (Vec<Source>, Option<&'static str>) {
        let sources = vec![
            Source {
                name: "alsa_output.pci-0000_00_1f.3.analog-stereo.monitor".into(),
                description: Some("Monitor of Built-in Audio Analog Stereo".into()),
                monitor: true,
            },
            Source {
                name: "alsa_input.pci-0000_00_1f.3.analog-stereo".into(),
                description: Some("Built-in Audio Analog Stereo".into()),
                monitor: false,
            },
        ];
        (sources, Some("alsa_input.pci-0000_00_1f.3.analog-stereo"))
    }

    #[test]
    fn the_microphone_is_named_as_the_desktop_names_it() {
        let (sources, default) = imac();
        let now = connected(&sources, default);
        assert_eq!(
            now.microphones,
            vec![Microphone {
                id: MicId::new("pulseaudio:alsa_input.pci-0000_00_1f.3.analog-stereo"),
                name: "Built-in Audio Analog Stereo".into(),
            }]
        );
        assert_eq!(
            choose(&[], &now).map(|m| m.name.as_str()),
            Some("Built-in Audio Analog Stereo")
        );
    }

    #[test]
    fn the_default_source_is_the_system_default() {
        let (sources, default) = imac();
        assert_eq!(
            connected(&sources, default).default,
            Some(MicId::new(
                "pulseaudio:alsa_input.pci-0000_00_1f.3.analog-stereo"
            ))
        );
    }

    #[test]
    fn a_monitor_is_never_chosen_even_as_the_default() {
        let (sources, _) = imac();
        let now = connected(
            &sources,
            Some("alsa_output.pci-0000_00_1f.3.analog-stereo.monitor"),
        );
        assert_eq!(now.microphones.len(), 1);
        assert_eq!(
            choose(&[], &now).map(|m| m.name.as_str()),
            Some("Built-in Audio Analog Stereo")
        );
    }

    #[test]
    fn a_source_without_a_description_is_named_by_its_name() {
        let source = |description: Option<&str>| Source {
            name: "alsa_input.usb-Blue_Yeti-00.analog-stereo".into(),
            description: description.map(str::to_owned),
            monitor: false,
        };
        for description in [None, Some(""), Some("  ")] {
            let now = connected(&[source(description)], None);
            assert_eq!(
                now.microphones[0].name,
                "alsa_input.usb-Blue_Yeti-00.analog-stereo"
            );
        }
    }

    #[test]
    fn the_order_matches_a_source_by_its_description() {
        // The configuration keeps the names the user saw.
        let (sources, default) = imac();
        let now = connected(&sources, default);
        let order = [Microphone {
            id: MicId::new(""),
            name: "Built-in Audio Analog Stereo".into(),
        }];
        assert_eq!(choose(&order, &now), now.microphones.first());
    }

    #[test]
    fn only_a_sources_id_names_a_source() {
        let built_in = MicId::new("pulseaudio:alsa_input.pci-0000_00_1f.3.analog-stereo");
        assert_eq!(
            source_name(&built_in),
            Some("alsa_input.pci-0000_00_1f.3.analog-stereo")
        );
        assert_eq!(source_name(&MicId::new("alsa:default")), None);
    }

    fn bytes(samples: &[f32]) -> Vec<u8> {
        samples.iter().flat_map(|s| s.to_le_bytes()).collect()
    }

    #[test]
    fn frames_come_out_as_samples() {
        let mut frames = Frames::new(2 * SAMPLE_BYTES);
        assert_eq!(
            frames.push(&bytes(&[0.5, -0.5, 1.0, 0.0])),
            &[0.5, -0.5, 1.0, 0.0]
        );
    }

    #[test]
    fn a_frame_cut_between_pieces_waits_for_its_end() {
        let mut frames = Frames::new(2 * SAMPLE_BYTES);
        let all = bytes(&[0.25, -0.25, 0.75, -0.75]);
        // Three bytes into the second sample of the first frame.
        assert!(frames.push(&all[..7]).is_empty());
        assert_eq!(frames.push(&all[7..13]), &[0.25, -0.25]);
        assert_eq!(frames.push(&all[13..]), &[0.75, -0.75]);
    }

    #[test]
    fn a_missing_source_reads_as_not_connected() {
        assert_eq!(
            CaptureError::from(ClientError::ServerError(PulseError::NoEntity)),
            CaptureError::NotConnected
        );
        assert_eq!(
            CaptureError::from(ClientError::ServerError(PulseError::Busy)),
            CaptureError::Busy
        );
    }
}
