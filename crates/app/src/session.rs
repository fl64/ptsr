//! The session: which file sits on which pad with what mode and volume, and the last folder.
//! `$XDG_DATA_HOME/ptsr/session.toml`; samples themselves are not copied.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use engine::pad_shape::{
    DEFAULT_VELOCITY_DB, HOLD_LOOP_LIMIT_MS, HOLD_NO_END, Shape, VELOCITY_LIMIT_DB,
};
use serde::{Deserialize, Serialize};

/// Bumped when the format changes; an older file is migrated, a newer one is refused.
/// 2: a pad can hold a slice of its file (`start`, `end`); version 1 files read as whole files.
/// 3: the cuts of each chopped file (`chops`) and pads linked to them (`link`, `epoch`);
/// version 2 slices are turned into chops when read.
// 4: project tempo and metronome preference; playback always opens stopped.
// 5: raw pattern A1 and the per-pad Pitch Gate switch.
const VERSION: u32 = 5;

fn default_bpm() -> f64 {
    engine::transport::DEFAULT_BPM
}

fn valid_bpm(bpm: f64) -> bool {
    bpm.is_finite() && (engine::transport::MIN_BPM..=engine::transport::MAX_BPM).contains(&bpm)
}

#[derive(Serialize, Deserialize, Debug, PartialEq)]
pub struct Session {
    pub version: u32,
    #[serde(default = "default_bpm")]
    pub bpm: f64,
    #[serde(default)]
    pub metronome: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pattern: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub patterns: Vec<PatternState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub browser_dir: Option<PathBuf>,
    /// Pad index (0..128) as text, TOML keys are strings; pads at defaults are left out.
    #[serde(default)]
    pub pads: BTreeMap<String, PadState>,
    /// Missing in older projects, whose pads use linear velocity.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pad_velocity_db: Option<u8>,
    /// Master volume; absent in older sessions, which reads as 0 dB.
    #[serde(default)]
    pub master_db: i8,
    /// The cuts of each chopped file, by file path.
    #[serde(default)]
    pub chops: BTreeMap<String, ChopState>,
    /// The open bank, 0..8 (35); absent in older sessions, which reads as bank 1.
    #[serde(default)]
    pub bank: u8,
    /// The older chops of a file that pads still play slices of (45), by file path;
    /// absent in older sessions, which reads as none.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub kept: BTreeMap<String, Vec<ChopState>>,
    /// The two shared effect slots (56); absent in older sessions, which read as a reverb
    /// in FX 1 and a delay in FX 2.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fx: Vec<FxState>,
}

/// Raw rows stay in file order, including hits outside the current loop.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct PatternState {
    pub slot: String,
    pub bars: u8,
    #[serde(default = "default_quantize")]
    pub quantize: String,
    #[serde(default = "default_strength")]
    pub strength: u8,
    #[serde(deserialize_with = "hit_rows")]
    pub hits: Vec<[u32; 4]>,
}

fn hit_rows<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Vec<[u32; 4]>, D::Error> {
    // This TOML reader can leave extra fixed-array elements unread. Check full rows.
    Vec::<Vec<u32>>::deserialize(d)?
        .into_iter()
        .map(|row| {
            row.try_into().map_err(|_| {
                serde::de::Error::custom("Each pattern hit must have exactly four integers.")
            })
        })
        .collect()
}

fn default_quantize() -> String {
    engine::pattern::Grid::default().to_string()
}

fn default_strength() -> u8 {
    engine::pattern::DEFAULT_STRENGTH
}

impl PatternState {
    pub fn checked(&self) -> Result<engine::pattern::RawPattern, String> {
        use engine::pattern::{Error, Hit, MAX_HITS, RawPattern};

        if self.hits.len() > MAX_HITS {
            return Err(Error::HitCount.to_string());
        }
        let grid = self.quantize.parse().map_err(|e: Error| e.to_string())?;
        let hits = self
            .hits
            .iter()
            .map(|&[tick, pad, velocity, gate]| {
                let velocity = u8::try_from(velocity).map_err(|_| Error::Velocity)?;
                Hit::new(tick, pad as usize, velocity, gate)
            })
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())?;
        // Quantize and Strength set the next captured hits (98c): playback plays saved ticks
        RawPattern::saved(self.bars, grid, self.strength, hits).map_err(|e| e.to_string())
    }
}

impl Session {
    fn validate_patterns(&self) -> Result<(), String> {
        match (self.pattern.as_deref(), self.patterns.as_slice()) {
            (None, []) => Ok(()),
            (Some("A1"), [pattern]) if pattern.slot == "A1" => pattern.checked().map(|_| ()),
            _ => Err("Use no pattern and no selection, or one A1 pattern selected as A1.".into()),
        }
    }
}

/// A shared effect slot in the project file (56): its kind and the parameters of each kind.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct FxState {
    /// `reverb` or `delay`.
    pub kind: String,
    pub size: u8,
    pub tone: u8,
    pub time_ms: u16,
    pub feedback: u8,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub return_level: Option<u8>,
    pub return_muted: bool,
}

/// The cuts of a file, in seconds.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct ChopState {
    pub start: f64,
    pub end: f64,
    pub cuts: Vec<f64>,
    /// The id of each cut; pads link to these ids, the range start is 0.
    pub ids: Vec<u32>,
    pub epoch: u32,
    pub next_id: u32,
}

impl Default for Session {
    fn default() -> Self {
        Self {
            version: VERSION,
            bpm: default_bpm(),
            metronome: false,
            pattern: None,
            patterns: Vec::new(),
            browser_dir: None,
            pads: BTreeMap::new(),
            pad_velocity_db: Some(DEFAULT_VELOCITY_DB),
            master_db: 0,
            chops: BTreeMap::new(),
            bank: 0,
            kept: BTreeMap::new(),
            fx: Vec::new(),
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct PadState {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file: Option<PathBuf>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub gate: bool,
    pub pitch_gate: bool,
    pub volume_db: i8,
    /// The gain of the sound itself in dB (138); absent in older sessions, which reads as 0.
    #[serde(skip_serializing_if = "no_gain")]
    pub sound_gain_db: f32,
    /// Pad pitch in semitones; absent in older sessions, which reads as 0.
    pub pitch: i8,
    /// Pad envelope times in ms; absent in older sessions, which reads as zeros:
    /// the pad sounds as it did before the envelope existed.
    pub attack_ms: u16,
    pub decay_ms: u16,
    pub release_ms: u16,
    #[serde(flatten)]
    pub shape: PadShape,
    /// The pad filter (44): `low-pass`, `high-pass`, `band`; absent or empty is off, so
    /// older projects open unchanged. The cutoff is absent at its default of 1 kHz.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub filter: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cutoff_hz: Option<f32>,
    #[serde(skip_serializing_if = "is_zero")]
    pub reso: u8,
    /// The pad drive and sends in percent (56); absent in older sessions, which reads as
    /// 0: the pad sounds as before the effects.
    #[serde(skip_serializing_if = "is_zero")]
    pub drive: u8,
    #[serde(skip_serializing_if = "no_sends")]
    pub sends: [u8; 2],
    /// The mute group (70), 1–8; absent in older sessions, which reads as 0: off, the pad
    /// rings on as before.
    #[serde(skip_serializing_if = "is_zero")]
    pub group: u8,
    /// The slice the pad plays, in seconds of the file; absent means the whole file.
    /// Seconds rather than frames, so a slice survives a change of the audio rate.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end: Option<f64>,
    /// Slice number shown after the file name; added without a version change, absent is none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub slice: Option<u16>,
    /// The pad follows the cuts of its file: the cut id at its slice start and the chop epoch.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub link: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub epoch: Option<u32>,
}

impl Default for PadState {
    fn default() -> Self {
        Self {
            file: None,
            name: None,
            gate: false,
            pitch_gate: true,
            volume_db: 0,
            sound_gain_db: 0.0,
            pitch: 0,
            attack_ms: 0,
            decay_ms: 0,
            release_ms: 0,
            shape: PadShape::default(),
            filter: String::new(),
            cutoff_hz: None,
            reso: 0,
            drive: 0,
            sends: [0, 0],
            group: 0,
            start: None,
            end: None,
            slice: None,
            link: None,
            epoch: None,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(default)]
pub struct PadShape {
    #[serde(skip_serializing_if = "is_zero_i8")]
    pub pan: i8,
    #[serde(skip_serializing_if = "is_zero_i8")]
    pub cents: i8,
    /// `HOLD_NO_END` is saved as `"no end"`.
    #[serde(skip_serializing_if = "is_zero_u16", with = "hold_field")]
    pub hold_ms: u16,
    #[serde(skip_serializing_if = "is_false")]
    pub exponential: bool,
    /// Absent inherits the project default. Minus one explicitly keeps linear velocity.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub velocity_db: Option<i8>,
    /// The pad loops its region (235).
    #[serde(rename = "loop", skip_serializing_if = "is_false")]
    pub looped: bool,
    #[serde(skip_serializing_if = "is_default_xfade")]
    pub xfade_ms: u16,
    /// The pad plays its region backward (236).
    #[serde(skip_serializing_if = "is_false")]
    pub reverse: bool,
}

pub use engine::pad_shape::DEFAULT_XFADE_MS;

impl Default for PadShape {
    fn default() -> Self {
        Self {
            pan: 0,
            cents: 0,
            hold_ms: 0,
            exponential: false,
            velocity_db: None,
            looped: false,
            xfade_ms: DEFAULT_XFADE_MS,
            reverse: false,
        }
    }
}

fn is_default_xfade(ms: &u16) -> bool {
    *ms == DEFAULT_XFADE_MS
}

mod hold_field {
    use engine::pad_shape::HOLD_NO_END;
    use serde::{Deserialize, Deserializer, Serializer};

    const NO_END: &str = "no end";

    pub fn serialize<S: Serializer>(hold: &u16, s: S) -> Result<S::Ok, S::Error> {
        if *hold == HOLD_NO_END {
            s.serialize_str(NO_END)
        } else {
            s.serialize_u16(*hold)
        }
    }

    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Hold {
        Ms(u16),
        Text(String),
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<u16, D::Error> {
        match Hold::deserialize(d)? {
            Hold::Ms(ms) => Ok(ms),
            Hold::Text(text) if text == NO_END => Ok(HOLD_NO_END),
            Hold::Text(text) => Err(serde::de::Error::custom(format!(
                "hold must be milliseconds or \"{NO_END}\", not \"{text}\""
            ))),
        }
    }
}

impl PadShape {
    pub fn with_default(self, velocity: Option<u8>) -> Shape {
        Shape {
            pan: self.pan,
            cents: self.cents,
            hold_ms: self.hold_ms,
            exponential: self.exponential,
            velocity_db: self
                .velocity_db
                .map_or(velocity, |db| u8::try_from(db).ok()),
            looped: self.looped,
            xfade_ms: self.xfade_ms,
            reverse: self.reverse,
        }
        .bounded()
    }

    pub fn bounded(mut self) -> Self {
        let shape = self.with_default(None);
        self.pan = shape.pan;
        self.cents = shape.cents;
        // The saved hold outlives a loop that is off: the engine plays at most 2000 ms of it.
        if self.hold_ms != HOLD_NO_END {
            self.hold_ms = self.hold_ms.min(HOLD_LOOP_LIMIT_MS);
        }
        self.xfade_ms = shape.xfade_ms;
        self.velocity_db = self
            .velocity_db
            .map(|db| db.clamp(-1, VELOCITY_LIMIT_DB as i8));
        self
    }
}

fn is_zero_i8(n: &i8) -> bool {
    *n == 0
}

fn is_zero_u16(n: &u16) -> bool {
    *n == 0
}

fn is_false(n: &bool) -> bool {
    !n
}

fn is_zero(n: &u8) -> bool {
    *n == 0
}

fn no_gain(db: &f32) -> bool {
    *db == 0.0
}

fn no_sends(s: &[u8; 2]) -> bool {
    *s == [0, 0]
}

impl PadState {
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }
}

pub fn path() -> PathBuf {
    crate::config::xdg_dir("XDG_DATA_HOME", ".local/share").join("session.toml")
}

/// No file gives an empty session; a broken or newer file is an error and is not overwritten.
pub fn load(path: &Path) -> Result<Session, String> {
    load_from(path, true)
}

/// Interactive project selection must not turn an absent target into empty state.
pub fn load_existing(path: &Path) -> Result<Session, String> {
    load_from(path, false)
}

fn load_from(path: &Path, missing_is_empty: bool) -> Result<Session, String> {
    let text = match std::fs::read_to_string(path) {
        Ok(t) => t,
        Err(e) if missing_is_empty && e.kind() == std::io::ErrorKind::NotFound => {
            return Ok(Session::default());
        }
        Err(e) => return Err(format!("{}: {e}", path.display())),
    };
    let s: Session =
        toml::from_str(&text).map_err(|e| format!("{}: {}", path.display(), e.message()))?;
    if s.version > VERSION {
        return Err(format!(
            "{}: made by a newer version ({})",
            path.display(),
            s.version
        ));
    }
    let mut s = s;
    if !valid_bpm(s.bpm) {
        return Err(format!(
            "{}: tempo must be finite and within 40–300 BPM",
            path.display()
        ));
    }
    if s.version < 5 && (s.pattern.is_some() || !s.patterns.is_empty()) {
        return Err(format!(
            "{}: pattern data requires session format 5",
            path.display()
        ));
    }
    s.validate_patterns()
        .map_err(|e| format!("{}: {e}", path.display()))?;
    s.bpm = engine::transport::tempo(s.bpm).unwrap();
    if s.version < 3 {
        chops_from_slices(&mut s);
    }
    Ok(s)
}

/// Version 2 kept only each pad's slice edges: the slices of one file become a chop with these
/// edges as cuts, and the pads are linked to it.
fn chops_from_slices(s: &mut Session) {
    let mut files: BTreeMap<String, Vec<f64>> = BTreeMap::new();
    for p in s.pads.values() {
        if let (Some(file), Some(_), Some(start), Some(end)) = (&p.file, p.slice, p.start, p.end) {
            let edges = files
                .entry(file.to_string_lossy().into_owned())
                .or_default();
            edges.extend([start, end]);
        }
    }
    for (file, mut edges) in files {
        edges.sort_by(f64::total_cmp);
        edges.dedup();
        let (Some(&start), Some(&end)) = (edges.first(), edges.last()) else {
            continue;
        };
        let cuts = edges[1..edges.len() - 1].to_vec();
        let ids: Vec<u32> = (1..=cuts.len() as u32).collect();
        for p in s.pads.values_mut() {
            let same = p.file.as_ref().is_some_and(|f| f.to_string_lossy() == file);
            if let (true, Some(_), Some(at)) = (same, p.slice, p.start) {
                p.link = Some(cuts.iter().position(|&c| c == at).map_or(0, |i| ids[i]));
                p.epoch = Some(1);
            }
        }
        let next_id = ids.len() as u32 + 1;
        s.chops.insert(
            file,
            ChopState {
                start,
                end,
                cuts,
                ids,
                epoch: 1,
                next_id,
            },
        );
    }
}

pub fn save(path: &Path, session: &Session) -> Result<(), String> {
    save_to(path, session, true)
}

/// Project folders must exist. Do not recreate one that disappears during saving.
pub fn save_project(path: &Path, session: &Session) -> Result<(), String> {
    save_to(path, session, false)
}

fn save_to(path: &Path, session: &Session, create_parent: bool) -> Result<(), String> {
    use std::io::Write;

    if !valid_bpm(session.bpm) {
        return Err(format!(
            "{}: tempo must be finite and within 40–300 BPM",
            path.display()
        ));
    }
    session
        .validate_patterns()
        .map_err(|e| format!("{}: {e}", path.display()))?;
    let mut value = toml::Value::try_from(session).map_err(|e| e.to_string())?;
    value["version"] = toml::Value::Integer(VERSION.into());
    value["bpm"] = toml::Value::Float(engine::transport::tempo(session.bpm).unwrap());
    let text = toml::to_string(&value).map_err(|e| e.to_string())?;
    let err = |e: std::io::Error| format!("{}: {e}", path.display());
    if create_parent && let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(err)?;
    }
    let tmp = path.with_extension("toml.tmp");
    // Exclusive creation refuses occupied paths, including symbolic and hard links.
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&tmp)
        .map_err(err)?;
    let result = file.write_all(text.as_bytes()).and_then(|()| file.flush());
    drop(file);
    let result = result.and_then(|()| replace_session(&tmp, path));
    if result.is_err() {
        // Creation succeeded, so only this attempt's temporary file is removed.
        let _ = std::fs::remove_file(&tmp);
    }
    result.map_err(err)
}

fn replace_session(tmp: &Path, path: &Path) -> std::io::Result<()> {
    std::fs::rename(tmp, path)
}

/// (11) The path as stored in a project's `project.toml`: inside the project folder it
/// is relative to it, outside it stays absolute. Lexical only: `..` and symlinks are
/// not resolved.
pub fn to_stored_path(project: &Path, path: &Path) -> PathBuf {
    path.strip_prefix(project)
        .map_or_else(|_| path.to_path_buf(), Path::to_path_buf)
}

/// (11) Back from the stored form: a relative path joins the project folder, an
/// absolute one stays as it is.
pub fn from_stored_path(project: &Path, stored: &Path) -> PathBuf {
    if stored.is_absolute() {
        stored.to_path_buf()
    } else {
        project.join(stored)
    }
}

#[cfg(test)]
mod pattern_tests;

#[cfg(test)]
mod pad_loop_tests;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_and_refuse_newer() {
        let dir = std::env::temp_dir().join(format!("ptsr-session-{}", std::process::id()));
        let path = dir.join("session.toml");
        assert_eq!(load(&path).unwrap(), Session::default());
        assert!(load_existing(&path).is_err());

        let mut s = Session {
            browser_dir: Some("/music/breaks".into()),
            master_db: -6,
            ..Default::default()
        };
        s.pads.insert(
            "21".into(),
            PadState {
                file: Some("/music/amen.wav".into()),
                name: None,
                gate: true,
                pitch_gate: true,
                volume_db: -6,
                sound_gain_db: 5.5,
                pitch: 0,
                attack_ms: 0,
                decay_ms: 0,
                release_ms: 0,
                shape: PadShape::default(),
                filter: "band".into(),
                cutoff_hz: Some(2_000.0),
                reso: 40,
                drive: 30,
                sends: [40, 0],
                group: 2,
                start: Some(0.548),
                end: Some(0.809),
                slice: Some(3),
                link: Some(7),
                epoch: Some(2),
            },
        );
        s.chops.insert(
            "/music/amen.wav".into(),
            ChopState {
                start: 0.0,
                end: 2.61,
                cuts: vec![0.548, 0.809],
                ids: vec![3, 7],
                epoch: 2,
                next_id: 8,
            },
        );
        save(&path, &s).unwrap();
        assert_eq!(load(&path).unwrap(), s);
        assert_eq!(load_existing(&path).unwrap(), s);

        // version 2 from 04a: three slices of one break, one whole file
        std::fs::write(
            &path,
            "version = 2\n\n[pads.0]\nfile = \"/b.wav\"\nstart = 0.0\nend = 0.5\nslice = 1\n\n[pads.1]\nfile = \"/b.wav\"\nstart = 0.5\nend = 1.0\nslice = 2\n\n[pads.7]\nfile = \"/b.wav\"\nstart = 1.0\nend = 2.0\nslice = 3\n\n[pads.9]\nfile = \"/k.wav\"\n",
        )
        .unwrap();
        let v2 = load(&path).unwrap();
        assert_eq!(load_existing(&path).unwrap(), v2);
        let chop = &v2.chops["/b.wav"];
        assert_eq!((chop.start, chop.end), (0.0, 2.0));
        assert_eq!(
            (chop.cuts.clone(), chop.ids.clone()),
            (vec![0.5, 1.0], vec![1, 2])
        );
        assert_eq!(v2.pads["0"].link, Some(0));
        assert_eq!(v2.pads["1"].link, Some(1));
        assert_eq!(v2.pads["7"].link, Some(2));
        assert_eq!(v2.pads["7"].epoch, Some(1));
        assert_eq!(v2.pads["9"].link, None, "a whole file stays free");
        assert!(!v2.chops.contains_key("/k.wav"));

        // a version 1 file, as 03 wrote it: still opens, pads play whole files
        std::fs::write(
            &path,
            "version = 1\nmaster_db = -3\n\n[pads.5]\nfile = \"/music/kick.wav\"\ngate = false\nvolume_db = -2\n",
        )
        .unwrap();
        let old = load(&path).unwrap();
        assert_eq!(old.master_db, -3);
        let pad = &old.pads["5"];
        assert_eq!((pad.start, pad.end, pad.volume_db), (None, None, -2));
        // spec: "Old session" — no envelope in the file, the pad sounds as it did
        assert_eq!((pad.attack_ms, pad.decay_ms, pad.release_ms), (0, 0, 0));

        std::fs::write(&path, "version = 99\n").unwrap();
        assert!(load(&path).unwrap_err().contains("newer"));
        assert!(load_existing(&path).unwrap_err().contains("newer"));
        std::fs::write(&path, "version = [\n").unwrap();
        assert!(load(&path).is_err());
        assert!(load_existing(&path).is_err());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn project_parent_disappears_before_replacement() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join(format!("../../target/save-parent-{}", std::process::id()));
        let parent = root.join("project");
        std::fs::create_dir_all(&parent).unwrap();
        let path = parent.join("project.toml");
        save_project(&path, &Session::default()).unwrap();
        let saved = std::fs::read(&path).unwrap();
        let tmp = path.with_extension("toml.tmp");
        std::fs::write(&tmp, "version = 3\nmaster_db = -6\n").unwrap();
        // The write has completed. The parent moves before the replacement step.
        let moved = root.join("moved");
        std::fs::rename(&parent, &moved).unwrap();
        assert!(replace_session(&tmp, &path).is_err());
        assert!(!parent.exists());
        assert_eq!(std::fs::read(moved.join("project.toml")).unwrap(), saved);
        assert!(save_project(&path, &Session::default()).is_err());
        assert!(!parent.exists());
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn relative_paths_inside_the_folder() {
        let project = Path::new("/p/MyBeat");
        let stored = to_stored_path(project, Path::new("/p/MyBeat/samples/a.wav"));
        assert_eq!(stored, Path::new("samples/a.wav"));
        assert_eq!(
            from_stored_path(project, &stored),
            Path::new("/p/MyBeat/samples/a.wav")
        );
    }

    #[test]
    fn outside_stays_absolute_and_untouched() {
        let project = Path::new("/p/MyBeat");
        let stored = to_stored_path(project, Path::new("/music/amen.wav"));
        assert_eq!(stored, Path::new("/music/amen.wav"));
        assert_eq!(
            from_stored_path(project, &stored),
            Path::new("/music/amen.wav")
        );
    }

    #[test]
    fn moving_the_project() {
        let stored = to_stored_path(
            Path::new("/old/MyBeat"),
            Path::new("/old/MyBeat/samples/a.wav"),
        );
        assert_eq!(stored, Path::new("samples/a.wav"));
        assert_eq!(
            from_stored_path(Path::new("/new/MyBeat"), &stored),
            Path::new("/new/MyBeat/samples/a.wav")
        );
    }
}

#[cfg(test)]
mod pad_shape_tests {
    use super::*;

    /// Scenario "Old pad playback survives a save and reopen".
    #[test]
    fn old_pad_playback_survives_a_save_and_reopen() {
        let input = r#"version = 5
pattern = "A1"
[[patterns]]
slot = "A1"
bars = 1
hits = [[0,0,64,0], [120,1,32,0]]
[pads.0]
file = "old.wav"
decay_ms = 80
"#;
        let old: Session = toml::from_str(input).unwrap();
        let mut pads = crate::pads::Pads::default();
        pads.restore(&old, 48_000);
        let legacy = Shape::default();
        assert_eq!(pads.play_shape(0), legacy);
        assert_eq!(pads.play_shape(1), legacy);
        assert_eq!(pads.decay_ms[0], 80);
        assert!(pads.first_assignment_shape(0).is_none());
        assert!(pads.first_assignment_shape(2).is_some());
        pads.file[2] = Some("new.wav".into());
        pads.shape[3].velocity_db = Some(-1);
        assert!(pads.first_assignment_shape(3).is_none());
        let written = toml::to_string(&pads.to_session(None, 48_000)).unwrap();
        let session: Session = toml::from_str(&written).unwrap();
        assert_eq!(session.patterns[0].hits, old.patterns[0].hits);
        let mut reopened = crate::pads::Pads::default();
        reopened.restore(&session, 48_000);
        assert_eq!(reopened.play_shape(0), legacy);
        assert_eq!(reopened.play_shape(1), legacy);
        assert_eq!(reopened.play_shape(2).velocity_db, Some(30));
        assert!(reopened.first_assignment_shape(2).is_none());
        assert!(reopened.first_assignment_shape(3).is_none());
        assert_eq!(reopened.decay_ms[0], 80);

        reopened.restore(&Session::default(), 48_000);
        assert_eq!(reopened.play_shape(1).velocity_db, Some(30));
    }
}
