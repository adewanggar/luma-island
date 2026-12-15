//! YouTube-aware lyric lookup. Display metadata is left unchanged.
use crate::{
    media::Command,
    model::{parse_lrc, Lyric},
};
use serde::Deserialize;
use std::{
    collections::VecDeque,
    sync::{
        atomic::{AtomicU64, Ordering},
        mpsc::{self, Sender},
        Arc,
    },
    thread,
    time::{Duration, Instant},
};
use windows::{
    core::HSTRING,
    Foundation::{AsyncStatus, Uri},
    Web::Http::HttpClient,
};

#[derive(Clone)]
pub struct Track {
    pub title: String,
    pub artist: String,
    pub duration: u64,
}
#[derive(Clone)]
pub struct Found {
    pub lines: Vec<Lyric>,
    pub synced: bool,
}
#[derive(Clone, Debug, PartialEq)]
pub enum Failure {
    NotFound,
    Metadata,
    Network,
    Timeout,
    InvalidResponse,
    Busy(u64),
    Cancelled,
}
impl Failure {
    pub fn status(&self) -> &'static str {
        match self {
            Self::NotFound => "No matching lyrics · click to retry",
            Self::Metadata => "Waiting for song information · retry",
            Self::Network => "Cannot reach lyrics service · retry",
            Self::Timeout => "Lyrics request timed out · retry",
            Self::InvalidResponse => "Lyrics service returned an error · retry",
            Self::Busy(_) => "Lyrics service busy · try again later",
            Self::Cancelled => "Open lyrics to search",
        }
    }
}
pub struct Reply {
    pub generation: u64,
    pub key: String,
    pub result: Result<Found, Failure>,
}
struct Request {
    generation: u64,
    key: String,
    track: Track,
}
pub struct Worker {
    tx: Option<Sender<Request>>,
    generation: Arc<AtomicU64>,
    join: Option<thread::JoinHandle<()>>,
}
impl Worker {
    pub fn start(out: Sender<Command>) -> Result<Self, String> {
        Self::spawn(out, lookup)
    }
    fn spawn<F>(out: Sender<Command>, lookup: F) -> Result<Self, String>
    where
        F: Fn(&Track, &AtomicU64, u64) -> Result<Found, Failure> + Send + 'static,
    {
        let (tx, rx) = mpsc::channel::<Request>();
        let generation = Arc::new(AtomicU64::new(0));
        let current = generation.clone();
        let join = thread::Builder::new()
            .name("Luma lyrics".into())
            .stack_size(512 * 1024)
            .spawn(move || {
                use windows::Win32::System::Com::*;
                let com = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED).is_ok() };
                let mut cache: VecDeque<(String, Found, Instant)> = VecDeque::new();
                let mut cooldown = Instant::now();
                while let Ok(mut request) = rx.recv() {
                    while let Ok(newer) = rx.try_recv() {
                        request = newer;
                    }
                    if current.load(Ordering::Relaxed) != request.generation {
                        continue;
                    }
                    let cache_key = format!(
                        "{}|{}|{}",
                        key(&request.track.title),
                        key(&request.track.artist),
                        request.track.duration / 1000
                    );
                    let result = if let Some((_, hit, _)) = cache.iter().find(|(k, _, at)| {
                        *k == cache_key && at.elapsed() < Duration::from_secs(1800)
                    }) {
                        Ok(hit.clone())
                    } else if Instant::now() < cooldown {
                        Err(Failure::Busy(
                            cooldown
                                .saturating_duration_since(Instant::now())
                                .as_secs()
                                .max(1),
                        ))
                    } else {
                        lookup(&request.track, &current, request.generation)
                    };
                    if current.load(Ordering::Relaxed) != request.generation {
                        continue;
                    }
                    if let Ok(found) = &result {
                        cache.retain(|(k, _, _)| *k != cache_key);
                        cache.push_back((cache_key, found.clone(), Instant::now()));
                        while cache.len() > 8 {
                            cache.pop_front();
                        }
                    }
                    if let Err(Failure::Busy(seconds)) = result {
                        cooldown = Instant::now() + Duration::from_secs(seconds);
                    }
                    if out
                        .send(Command::LyricsReady(Reply {
                            generation: request.generation,
                            key: request.key,
                            result,
                        }))
                        .is_err()
                    {
                        break;
                    }
                }
                if com {
                    unsafe {
                        CoUninitialize();
                    }
                }
            })
            .map_err(|e| e.to_string())?;
        Ok(Self {
            tx: Some(tx),
            generation,
            join: Some(join),
        })
    }
    pub fn request(&self, key: String, track: Track) {
        let generation = self.generation.fetch_add(1, Ordering::Relaxed) + 1;
        if let Some(tx) = &self.tx {
            let _ = tx.send(Request {
                generation,
                key,
                track,
            });
        }
    }
    pub fn cancel(&self) {
        self.generation.fetch_add(1, Ordering::Relaxed);
    }
    pub fn current(&self, reply: &Reply) -> bool {
        self.generation.load(Ordering::Relaxed) == reply.generation
    }
}
impl Drop for Worker {
    fn drop(&mut self) {
        self.cancel();
        self.tx.take();
        if let Some(join) = self.join.take() {
            let _ = join.join();
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
struct Identity {
    title: String,
    artist: String,
}
fn key(text: &str) -> String {
    text.chars()
        .flat_map(char::to_lowercase)
        .filter(|c| c.is_alphanumeric())
        .collect()
}
fn tidy(text: &str) -> String {
    text.replace(['–', '—'], "-")
        .replace(['’', '‘'], "'")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .trim_matches(|c: char| c.is_whitespace() || c == '|' || c == '"')
        .to_owned()
}
fn promotion(text: &str) -> bool {
    let words: Vec<_> = text
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_lowercase)
        .collect();
    !words.is_empty()
        && words.iter().all(|w| {
            [
                "official",
                "music",
                "video",
                "audio",
                "lyric",
                "lyrics",
                "visualizer",
                "hd",
                "4k",
                "1080p",
                "720p",
                "mv",
                "m",
                "v",
                "lirik",
                "klip",
            ]
            .contains(&w.as_str())
        })
}
fn title(text: &str) -> String {
    let mut out = String::new();
    let chars: Vec<_> = text.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if let Some(close) = match chars[i] {
            '(' => Some(')'),
            '[' => Some(']'),
            _ => None,
        } {
            if let Some(end) = chars[i + 1..]
                .iter()
                .position(|c| *c == close)
                .map(|p| i + 1 + p)
            {
                let inside: String = chars[i + 1..end].iter().collect();
                if promotion(&inside) {
                    out.push(' ');
                    i = end + 1;
                    continue;
                }
            }
        }
        out.push(chars[i]);
        i += 1;
    }
    let mut out = tidy(&out);
    for suffix in [
        " - YouTube Music",
        " - YouTube",
        " | YouTube",
        " | YouTube Music",
    ] {
        if out.to_lowercase().ends_with(&suffix.to_lowercase()) {
            out.truncate(out.len() - suffix.len());
        }
    }
    for separator in [" | ", " - "] {
        if let Some((base, suffix)) = out.rsplit_once(separator) {
            if promotion(suffix) {
                out = base.to_owned();
            }
        }
    }
    tidy(&out)
}
fn artist(text: &str) -> String {
    let mut value = tidy(text.split(" — ").next().unwrap_or(""));
    for suffix in [" - Topic", "VEVO", " Official"] {
        if value.to_lowercase().ends_with(&suffix.to_lowercase()) {
            value.truncate(value.len() - suffix.len());
            value = value.trim().to_owned();
        }
    }
    if ["youtube", "youtubemusic", "variousartists"].contains(&key(&value).as_str()) {
        value.clear();
    }
    value
}
fn identities(track: &Track) -> Vec<Identity> {
    let raw = Identity {
        title: title(&track.title),
        artist: artist(&track.artist),
    };
    let mut values = Vec::new();
    if let Some((left, right)) = raw.title.split_once(" - ") {
        let parsed = if !raw.artist.is_empty() && key(right) == key(&raw.artist) {
            Identity {
                title: title(left),
                artist: artist(right),
            }
        } else {
            Identity {
                title: title(right),
                artist: artist(left),
            }
        };
        let plausible = raw.artist.is_empty()
            || key(&parsed.artist) == key(&raw.artist)
            || title(&track.title) != tidy(&track.title);
        if plausible && !parsed.title.is_empty() && !parsed.artist.is_empty() {
            values.push(parsed);
        }
    }
    values.push(raw.clone());
    if values.len() == 1 {
        if let Some((left, right)) = raw.title.split_once(" - ") {
            let parsed = Identity {
                title: title(right),
                artist: artist(left),
            };
            if !parsed.title.is_empty() && !parsed.artist.is_empty() {
                values.push(parsed);
            }
        }
    }
    values.retain(|v| !v.title.is_empty());
    values.dedup();
    values
}
fn queries(track: &Track) -> Vec<String> {
    let identities = identities(track);
    let mut out = Vec::new();
    for value in &identities {
        let mut query = format!("track_name={}", urlencoding::encode(&value.title));
        if !value.artist.is_empty() {
            query.push_str(&format!(
                "&artist_name={}",
                urlencoding::encode(&value.artist)
            ));
        }
        if !out.contains(&query) {
            out.push(query);
        }
    }
    if let Some(primary) = identities.first() {
        for query in [
            format!("track_name={}", urlencoding::encode(&primary.title)),
            format!(
                "q={}",
                urlencoding::encode(&format!("{} {}", primary.artist, primary.title).trim())
            ),
        ] {
            if !out.contains(&query) {
                out.push(query);
            }
        }
    }
    out.truncate(4);
    out
}
#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct Record {
    track_name: String,
    name: String,
    artist_name: String,
    duration: f64,
    synced_lyrics: Option<String>,
    plain_lyrics: Option<String>,
}
fn version(text: &str) -> Vec<String> {
    let words: Vec<_> = text
        .split(|c: char| !c.is_alphanumeric())
        .map(str::to_lowercase)
        .collect();
    [
        "live",
        "remix",
        "acoustic",
        "cover",
        "instrumental",
        "slowed",
        "sped",
        "spedup",
        "reverb",
        "extended",
        "edit",
        "nightcore",
        "karaoke",
    ]
    .iter()
    .filter(|word| words.iter().any(|w| w == **word))
    .map(|s| s.to_string())
    .collect()
}
fn lead_artist(text: &str) -> String {
    let name = text.to_lowercase();
    let lead = [" feat.", " featuring ", " ft.", " x ", " & ", ",", " / "]
        .iter()
        .fold(name.as_str(), |s, sep| {
            s.split_once(sep).map_or(s, |(a, _)| a)
        });
    key(lead)
}

fn video_margin(duration: u64) -> u64 {
    (duration / 8).clamp(8_000, 30_000)
}

fn score(record: &Record, track: &Track, ids: &[Identity]) -> Option<(bool, u64)> {
    let distance = (track.duration > 0 && record.duration > 0.0).then(|| {
        track
            .duration
            .abs_diff((record.duration * 1000.0).round() as u64)
    });
    // A music video can have an intro/outro. Don't fit the timing of a short,
    // extended or unrelated recording to the player by stretching every line.
    if distance.is_some_and(|delta| delta > video_margin(track.duration)) {
        return None;
    }
    let record_title = title(if record.track_name.is_empty() {
        &record.name
    } else {
        &record.track_name
    });
    ids.iter()
        .filter_map(|identity| {
            let a = key(&identity.title);
            let b = key(&record_title);
            if a.is_empty() || version(&identity.title) != version(&record_title) {
                return None;
            }
            let exact_title = a == b;
            if !exact_title {
                let aw: Vec<_> = identity
                    .title
                    .split(|c: char| !c.is_alphanumeric())
                    .filter(|s| !s.is_empty())
                    .map(str::to_lowercase)
                    .collect();
                let bw: Vec<_> = record_title
                    .split(|c: char| !c.is_alphanumeric())
                    .filter(|s| !s.is_empty())
                    .map(str::to_lowercase)
                    .collect();
                let common = aw
                    .iter()
                    .filter(|w| bw.contains(w))
                    .count()
                    .min(bw.iter().filter(|w| aw.contains(w)).count());
                if common == 0 || common * 5 < aw.len().max(bw.len()) * 4 {
                    return None;
                }
            }
            let a = lead_artist(&identity.artist);
            let b = lead_artist(&artist(&record.artist_name));
            let known_artist = !a.is_empty() && !b.is_empty();
            if known_artist {
                if a != b {
                    return None;
                }
            } else if !exact_title || !distance.is_some_and(|d| d <= 2000) {
                return None;
            }
            Some((known_artist && exact_title, distance.unwrap_or(u64::MAX)))
        })
        .max()
}

fn lines(record: &Record, duration: u64) -> Option<Found> {
    let mut lines = parse_lrc(record.synced_lyrics.as_deref().unwrap_or(""));
    // A single cue, repeated zero stamps, or a lone timed heading should never
    // trap the user on one line. Musical rests don't count as distinct vocals.
    let rest = |line: &Lyric| line.text.is_empty() || line.text == "♪";
    let mut vocals = lines
        .iter()
        .filter(|line| !rest(line) && (duration == 0 || line.millis < duration));
    let synced = vocals
        .next()
        .is_some_and(|first| vocals.any(|line| line.millis > first.millis));
    if synced {
        // A video with a shortened intro may need a negative manual offset.
        // Preserve the final cues that can become reachable after alignment.
        let end = duration.saturating_add(video_margin(duration));
        lines.retain(|line| duration == 0 || line.millis < end);
        // A timed blank releases the previous line during an instrumental.
        // Keep the vocal if a blank shares its timestamp.
        lines.dedup_by(|next, current| {
            if next.millis != current.millis {
                return false;
            }
            if rest(current) {
                std::mem::swap(current, next);
            }
            rest(next)
        });
        for line in &mut lines {
            if line.text.is_empty() {
                line.text = "♪".into();
            }
        }
    } else {
        let plain = record.plain_lyrics.as_deref().unwrap_or("").trim();
        if plain.is_empty() {
            lines.retain(|line| !rest(line));
            for line in &mut lines {
                line.millis = 0;
            }
        } else {
            lines = plain
                .lines()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .take(2048)
                .map(|text| Lyric {
                    millis: 0,
                    text: text.into(),
                })
                .collect();
        }
    }
    (!lines.is_empty()).then_some(Found { lines, synced })
}

fn choose(body: &str, track: &Track) -> Result<Found, Failure> {
    if body.len() > 2 * 1024 * 1024 {
        return Err(Failure::InvalidResponse);
    }
    let records: Vec<Record> = serde_json::from_str(body).map_err(|_| Failure::InvalidResponse)?;
    let ids = identities(track);
    records
        .iter()
        .enumerate()
        .filter_map(|(index, record)| {
            let (exact, distance) = score(record, track, &ids)?;
            let found = lines(record, track.duration)?;
            let rank = (exact, found.synced, std::cmp::Reverse((distance, index)));
            Some((rank, found))
        })
        .max_by_key(|(rank, _)| *rank)
        .map(|(_, found)| found)
        .ok_or(Failure::NotFound)
}

// The first search may contain only a transcript. Keep it as a fallback
// while trying the remaining YouTube identities for a timed match.
fn search(
    track: &Track,
    mut fetch: impl FnMut(usize, &str) -> Result<String, Failure>,
) -> Result<Found, Failure> {
    if track.title.len() > 1000 || track.artist.len() > 1000 {
        return Err(Failure::Metadata);
    }
    let queries = queries(track);
    if queries.is_empty() {
        return Err(Failure::Metadata);
    }
    let mut fallback = None;
    for (index, query) in queries.iter().enumerate() {
        match fetch(index, query).and_then(|body| choose(&body, track)) {
            Ok(found) if found.synced => return Ok(found),
            Ok(found) => {
                fallback.get_or_insert(found);
            }
            Err(Failure::NotFound) => {}
            Err(Failure::Network | Failure::Timeout | Failure::InvalidResponse)
                if fallback.is_some() =>
            {
                break
            }
            Err(error) => return Err(error),
        }
    }
    fallback.ok_or(Failure::NotFound)
}

fn lookup(track: &Track, current: &AtomicU64, generation: u64) -> Result<Found, Failure> {
    let client = HttpClient::new().map_err(|_| Failure::Network)?;
    let agent = format!(
        "Luma/{} (https://github.com/adewanggar/luma-island)",
        env!("CARGO_PKG_VERSION")
    );
    let _ = client.DefaultRequestHeaders().and_then(|h| {
        h.TryAppendWithoutValidation(&HSTRING::from("User-Agent"), &HSTRING::from(agent))
    });
    let deadline = Instant::now() + Duration::from_secs(20);
    macro_rules! wait {
        ($operation:expr) => {{
            let operation = $operation.map_err(|_| Failure::Network)?;
            let start = Instant::now();
            while operation.Status().map_err(|_| Failure::Network)? == AsyncStatus::Started {
                if current.load(Ordering::Relaxed) != generation {
                    let _ = operation.Cancel();
                    return Err(Failure::Cancelled);
                }
                if start.elapsed() > Duration::from_secs(7) || Instant::now() > deadline {
                    let _ = operation.Cancel();
                    return Err(Failure::Timeout);
                }
                thread::sleep(Duration::from_millis(20));
            }
            operation.GetResults().map_err(|_| Failure::Network)?
        }};
    }
    search(track, |i, query| {
        if i > 0 {
            thread::sleep(Duration::from_millis(250));
        }
        if current.load(Ordering::Relaxed) != generation {
            return Err(Failure::Cancelled);
        }
        let uri = Uri::CreateUri(&HSTRING::from(format!(
            "https://lrclib.net/api/search?{query}"
        )))
        .map_err(|_| Failure::Metadata)?;
        let response = wait!(client.GetAsync(&uri));
        let status = response.StatusCode().map_err(|_| Failure::Network)?.0;
        if status == 429 || status == 503 {
            let seconds = response
                .Headers()
                .ok()
                .and_then(|h| h.RetryAfter().ok())
                .and_then(|v| v.Delta().ok())
                .and_then(|v| v.Value().ok())
                .map(|t| (t.Duration.max(0) as u64 / 10_000_000).max(1))
                .unwrap_or(5)
                .min(3600);
            return Err(Failure::Busy(seconds));
        }
        if status != 200 {
            return Err(Failure::Network);
        }
        let content = response.Content().map_err(|_| Failure::Network)?;
        Ok(wait!(content.ReadAsStringAsync()).to_string())
    })
}

pub fn live_check() -> Result<Vec<String>, String> {
    use windows::Win32::System::Com::*;
    let com = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED).is_ok() };
    let track = Track {
        title: "Naykilla - MMG (My Mine Gueh) (Official Music Video)".into(),
        artist: "antinrml".into(),
        duration: 193000,
    };
    let result = lookup(&track, &AtomicU64::new(1), 1);
    if com {
        unsafe {
            CoUninitialize();
        }
    }
    let found = result.map_err(|e| format!("Lyrics live check: {}", e.status()))?;
    if !found.synced || found.lines.is_empty() {
        return Err("MMG lookup did not return timed lyrics".into());
    }
    Ok(vec!["PASS live LRCLIB lookup resolves Naykilla MMG from a YouTube video title and publisher channel".into()])
}

#[cfg(test)]
mod tests {
    use super::*;
    fn mmg() -> Track {
        Track {
            title: "Naykilla - MMG (My Mine Gueh) (Official Music Video)".into(),
            artist: "antinrml".into(),
            duration: 193000,
        }
    }
    fn body() -> String {
        serde_json::json!([
            {"trackName":"MMG (My Mine Gueh)","name":"MMG (My Mine Gueh)","artistName":"Naykilla","duration":78,"syncedLyrics":"[00:00.00]Short fixture\n[00:04]Second"},
            {"trackName":"MMG (My Mine Gueh)","name":"MMG (My Mine Gueh)","artistName":"Naykilla","duration":193,"syncedLyrics":"[00:03.00]Matching fixture\n[00:06]Second"},
            {"trackName":"MMG (My Mine Gueh) (live)","artistName":"Naykilla","duration":193,"syncedLyrics":"[00:00.00]Live fixture\n[00:04]Second"}
        ]).to_string()
    }
    #[test]
    fn youtube_title_resolves_artist_separately_from_publisher() {
        let ids = identities(&mmg());
        assert_eq!(
            ids[0],
            Identity {
                title: "MMG (My Mine Gueh)".into(),
                artist: "Naykilla".into()
            }
        );
        assert!(queries(&mmg())[0].contains("artist_name=Naykilla"));
        let found = choose(&body(), &mmg()).unwrap();
        assert!(found.synced);
        assert_eq!(found.lines[0].text, "Matching fixture");
    }
    #[test]
    fn keeps_versions_and_song_subtitles() {
        assert_eq!(
            title("Song (Acoustic) [Official Audio] - YouTube"),
            "Song (Acoustic)"
        );
        assert_eq!(artist("Naykilla - Topic"), "Naykilla");
        assert_eq!(artist("ArtistVEVO"), "Artist");
        let track = Track {
            title: "Song".into(),
            artist: "Artist".into(),
            duration: 0,
        };
        let data =
            r#"[{"trackName":"Song (Remix)","artistName":"Artist","plainLyrics":"Wrong version"}]"#;
        assert!(matches!(choose(data, &track), Err(Failure::NotFound)));
    }
    #[test]
    fn empty_synced_lyrics_fall_back_to_plain_without_seeking() {
        let track = Track {
            title: "Song".into(),
            artist: "Artist".into(),
            duration: 0,
        };
        let data = r#"[{"trackName":"Song","name":"Song","artistName":"Artist","syncedLyrics":"","plainLyrics":"First fixture\n\nSecond fixture"}]"#;
        let found = choose(data, &track).unwrap();
        assert!(!found.synced);
        assert_eq!(found.lines.len(), 2);
        assert!(matches!(
            choose("<html>Unavailable</html>", &track),
            Err(Failure::InvalidResponse)
        ));
        assert!(matches!(choose("[]", &track), Err(Failure::NotFound)));
    }
    #[test]
    fn prefers_timed_match_even_with_a_video_intro_and_second_query() {
        let plain = r#"{"trackName":"MMG (My Mine Gueh)","artistName":"Naykilla","duration":193,"plainLyrics":"Transcript"}"#;
        let timed = r#"{"trackName":"MMG (My Mine Gueh)","artistName":"Naykilla","duration":185,"syncedLyrics":"[00:01]Start\n[00:05]Next"}"#;
        let found = choose(&format!("[{plain},{timed}]"), &mmg()).unwrap();
        assert!(found.synced);
        let found = search(&mmg(), |i, _| match i {
            0 => Ok(format!("[{plain}]")),
            1 => Ok(format!("[{timed}]")),
            _ => panic!("should stop after a timed match"),
        })
        .unwrap();
        assert_eq!(found.lines[1].millis, 5000);
        let found = search(&mmg(), |i, _| match i {
            0 => Ok(format!("[{plain}]")),
            _ => Err(Failure::Timeout),
        })
        .unwrap();
        assert!(!found.synced);
        assert_eq!(found.lines[0].text, "Transcript");
    }
    #[test]
    fn repeated_zero_or_unreachable_times_are_readable_without_seek() {
        for lrc in [
            "[00:00]A\n[00:00]B\n[02:10]",
            "[00:10]A\n[04:00]B",
            "[00:00]Heading",
        ] {
            let record = Record {
                synced_lyrics: Some(lrc.into()),
                plain_lyrics: Some("First\nSecond".into()),
                ..Default::default()
            };
            let found = lines(&record, 193000).unwrap();
            assert!(!found.synced);
            assert_eq!(found.lines[1].text, "Second");
        }
    }
    #[test]
    fn picks_the_nearest_timed_version_and_preserves_the_tail_for_alignment() {
        let data = serde_json::json!([
            {"trackName":"MMG (My Mine Gueh)", "artistName":"Naykilla", "duration":210, "syncedLyrics":"[00:05]Wrong\n[00:07]Edition"},
            {"trackName":"MMG (My Mine Gueh)", "artistName":"Naykilla", "duration":197, "syncedLyrics":"[00:05]First\n[00:07]Second\n[03:14]Last"}
        ]);
        let found = choose(&data.to_string(), &mmg()).unwrap();
        assert!(found.synced);
        assert_eq!(found.lines[2].millis, 194000);
    }
    #[test]
    fn timed_breaks_release_the_previous_line_but_never_hide_a_vocal() {
        let record = Record {
            synced_lyrics: Some("[00:02]Start\n[00:07]\n[00:10]\n[00:10]Next\n[00:10]".into()),
            ..Default::default()
        };
        let found = lines(&record, 193000).unwrap();
        assert!(found.synced);
        assert_eq!(found.lines.len(), 3);
        assert_eq!(found.lines[1].text, "♪");
        assert_eq!(found.lines[1].millis, 7000);
        assert_eq!(found.lines[2].text, "Next");
    }
    #[test]
    fn rejects_similar_artists_versions_and_unrelated_durations() {
        let data = serde_json::json!([
            {"trackName":"MMG (My Mine Gueh)", "artistName":"NaykillaFan", "duration":193, "plainLyrics":"Fan"},
            {"trackName":"MMG (My Mine Gueh) (Sped Up)", "artistName":"Naykilla", "duration":193, "plainLyrics":"Fast"},
            {"trackName":"MMG (My Mine Gueh)", "artistName":"Naykilla", "duration":44, "plainLyrics":"Clip"}
        ]);
        assert!(matches!(
            choose(&data.to_string(), &mmg()),
            Err(Failure::NotFound)
        ));
    }
    #[test]
    fn worker_discards_previous_song_and_caches_success() {
        use std::sync::atomic::AtomicUsize;
        let (out, rx) = mpsc::channel();
        let (entered, started) = mpsc::channel();
        let calls = Arc::new(AtomicUsize::new(0));
        let count = calls.clone();
        let worker = Worker::spawn(out, move |track, current, generation| {
            count.fetch_add(1, Ordering::Relaxed);
            if track.title == "old" {
                entered.send(()).unwrap();
                while current.load(Ordering::Relaxed) == generation {
                    thread::sleep(Duration::from_millis(2));
                }
            }
            Ok(Found {
                lines: vec![],
                synced: true,
            })
        })
        .unwrap();
        let old = Track {
            title: "old".into(),
            artist: "artist".into(),
            duration: 0,
        };
        worker.request("old".into(), old);
        started.recv_timeout(Duration::from_secs(2)).unwrap();
        worker.request("new".into(), mmg());
        let Command::LyricsReady(reply) = rx.recv_timeout(Duration::from_secs(2)).unwrap() else {
            panic!()
        };
        assert_eq!(reply.key, "new");
        assert!(worker.current(&reply));
        worker.request("cached".into(), mmg());
        let Command::LyricsReady(reply) = rx.recv_timeout(Duration::from_secs(2)).unwrap() else {
            panic!()
        };
        assert_eq!(reply.key, "cached");
        assert_eq!(calls.load(Ordering::Relaxed), 2);
    }
    #[test]
    fn worker_respects_provider_cooldown() {
        let (out, rx) = mpsc::channel();
        let calls = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let count = calls.clone();
        let worker = Worker::spawn(out, move |_, _, _| {
            count.fetch_add(1, Ordering::Relaxed);
            Err(Failure::Busy(10))
        })
        .unwrap();
        for name in ["one", "two"] {
            worker.request(name.into(), mmg());
            let Command::LyricsReady(reply) = rx.recv_timeout(Duration::from_secs(2)).unwrap()
            else {
                panic!()
            };
            assert!(matches!(reply.result, Err(Failure::Busy(_))));
        }
        assert_eq!(calls.load(Ordering::Relaxed), 1);
    }
}
