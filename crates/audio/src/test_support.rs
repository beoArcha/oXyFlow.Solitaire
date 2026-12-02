//! Minimal Standard MIDI File and style TOML builders for `oxysol-audio` tests.

use std::collections::BTreeMap;

use oxysol_music::{Hit, Role};

use crate::library::{Assets, FileAsset, Library, LibraryError, StyleAsset};
use crate::settings::{Rule, Settings};

pub const RATE: u32 = 44_100;
pub const LEAD_PROGRAM: u8 = 73;
const TICKS_PER_QUARTER: u16 = 480;

#[derive(Debug, Clone, Copy)]
pub enum MidiEvent {
    Program { channel: u8, program: u8 },
    NoteOn { channel: u8, key: u8, velocity: u8 },
    NoteOff { channel: u8, key: u8 },
    EndOfTrack,
}

pub fn smf_bytes(events: &[(u32, MidiEvent)]) -> Vec<u8> {
    let mut track = Vec::new();
    for &(delta, event) in events {
        push_vlq(&mut track, delta);
        match event {
            MidiEvent::Program { channel, program } => {
                track.push(0xC0 | (channel & 0x0F));
                track.push(program & 0x7F);
            }
            MidiEvent::NoteOn {
                channel,
                key,
                velocity,
            } => {
                track.push(0x90 | (channel & 0x0F));
                track.push(key & 0x7F);
                track.push(velocity & 0x7F);
            }
            MidiEvent::NoteOff { channel, key } => {
                track.push(0x80 | (channel & 0x0F));
                track.push(key & 0x7F);
                track.push(0);
            }
            MidiEvent::EndOfTrack => {
                track.extend_from_slice(&[0xFF, 0x2F, 0x00]);
            }
        }
    }

    let mut out = Vec::new();
    out.extend_from_slice(b"MThd");
    out.extend_from_slice(&6u32.to_be_bytes());
    out.extend_from_slice(&0u16.to_be_bytes());
    out.extend_from_slice(&1u16.to_be_bytes());
    out.extend_from_slice(&TICKS_PER_QUARTER.to_be_bytes());
    out.extend_from_slice(b"MTrk");
    out.extend_from_slice(&(track.len() as u32).to_be_bytes());
    out.extend_from_slice(&track);
    out
}

fn push_vlq(out: &mut Vec<u8>, mut value: u32) {
    let mut buf = [0u8; 4];
    let mut count = 0;
    loop {
        buf[count] = (value & 0x7F) as u8;
        count += 1;
        value >>= 7;
        if value == 0 {
            break;
        }
    }
    for i in (0..count).rev() {
        let mut byte = buf[i];
        if i > 0 {
            byte |= 0x80;
        }
        out.push(byte);
    }
}

pub fn melody_midi(pitches: &[u8], note_ticks: u32) -> Vec<u8> {
    let mut events = vec![(
        0,
        MidiEvent::Program {
            channel: 0,
            program: LEAD_PROGRAM,
        },
    )];
    for &pitch in pitches {
        events.push((
            0,
            MidiEvent::NoteOn {
                channel: 0,
                key: pitch,
                velocity: 100,
            },
        ));
        events.push((
            note_ticks,
            MidiEvent::NoteOff {
                channel: 0,
                key: pitch,
            },
        ));
    }
    events.push((0, MidiEvent::EndOfTrack));
    smf_bytes(&events)
}

pub fn note_midi(pitch: u8, ticks: u32) -> Vec<u8> {
    melody_midi(&[pitch], ticks)
}

pub fn kit_toml(name: Option<&str>, lead_override: &str, legacy_cues: bool) -> String {
    let mut out = String::new();
    if let Some(display) = name {
        out.push_str(&format!("name = \"{display}\"\n\n"));
    }
    if legacy_cues {
        out.push_str("[cues]\ncard_pick = \"card_pick.mid\"\n\n");
    }
    for role in Role::PITCHED {
        out.push_str(&format!("[role.{}]\n", role.name()));
        if role == Role::Lead && !lead_override.is_empty() {
            out.push_str(lead_override);
        } else {
            out.push_str("waveform = \"sine\"\nattack = 0.005\ndecay = 0.0\nsustain = 1.0\nrelease = 0.05\ngain = 0.4\n");
        }
        out.push('\n');
    }
    for hit in Hit::ALL {
        out.push_str(&format!(
            "[hit.{}]\nwaveform = \"noise\"\nattack = 0.001\ndecay = 0.05\nsustain = 0.0\nrelease = 0.02\ngain = 0.3\n\n",
            hit.name()
        ));
    }
    out
}

pub fn sample_manifest() -> &'static str {
    concat!(
        "version = 1\n\n",
        "[[sound]]\nid = \"jazz_1\"\nkind = \"music\"\ntitle = \"Jazz One\"\n",
        "tags = [\"in-game\", \"jazz\"]\nfile = \"music/jazz_1.mid\"\nsha512 = \"00\"\n\n",
        "[[sound]]\nid = \"calm_1\"\nkind = \"music\"\ntitle = \"Calm One\"\n",
        "tags = [\"in-game\", \"calm\"]\nfile = \"music/calm_1.mid\"\nsha512 = \"00\"\n\n",
        "[[sound]]\nid = \"pop_1\"\nkind = \"music\"\ntitle = \"Pop One\"\n",
        "tags = [\"in-game\", \"pop\"]\nfile = \"music/pop_1.mid\"\nsha512 = \"00\"\n\n",
        "[[sound]]\nid = \"electro_1\"\nkind = \"music\"\ntitle = \"Electro One\"\n",
        "tags = [\"in-game\", \"electro\"]\nfile = \"music/electro_1.mid\"\nsha512 = \"00\"\n\n",
        "[[sound]]\nid = \"menu_1\"\nkind = \"music\"\ntitle = \"Menu One\"\n",
        "tags = [\"main-menu\"]\nfile = \"music/menu_1.mid\"\nsha512 = \"00\"\n\n",
        "[[sound]]\nid = \"menu_2\"\nkind = \"music\"\ntitle = \"Menu Two\"\n",
        "tags = [\"main-menu\"]\nfile = \"music/menu_2.mid\"\nsha512 = \"00\"\n\n",
        "[[sound]]\nid = \"drum_roll_1\"\nkind = \"win\"\ntitle = \"Drum Roll\"\n",
        "tags = [\"drums\"]\nfile = \"win/drum_roll_1.mid\"\nsha512 = \"00\"\n\n",
        "[[sound]]\nid = \"trumpets_1\"\nkind = \"win\"\ntitle = \"Trumpets\"\n",
        "tags = [\"trumpets\"]\nfile = \"win/trumpets_1.mid\"\nsha512 = \"00\"\n\n",
        "[[sound]]\nid = \"card_pick\"\nstyle = \"default\"\nkind = \"effect\"\ntitle = \"Card Pick\"\n",
        "tags = [\"board\", \"move\"]\nfile = \"default/card_pick.mid\"\nsha512 = \"00\"\n\n",
        "[[sound]]\nid = \"card_pick\"\nstyle = \"retro\"\nkind = \"effect\"\ntitle = \"Card Pick\"\n",
        "tags = [\"board\", \"move\"]\nfile = \"retro/card_pick.mid\"\nsha512 = \"00\"\n\n",
        "[[sound]]\nid = \"menu_select\"\nstyle = \"default\"\nkind = \"effect\"\ntitle = \"Menu Select\"\n",
        "tags = [\"interface\", \"notice\"]\nfile = \"default/menu_select.mid\"\nsha512 = \"00\"\n",
    )
}

pub struct TestBundle {
    pub default_style: String,
    pub retro_style: String,
    pub jazz: Vec<u8>,
    pub calm: Vec<u8>,
    pub pop: Vec<u8>,
    pub electro: Vec<u8>,
    pub menu: Vec<u8>,
    pub menu2: Vec<u8>,
    pub win: Vec<u8>,
    pub win2: Vec<u8>,
    pub pick_default: Vec<u8>,
    pub pick_retro: Vec<u8>,
    pub select_default: Vec<u8>,
}

impl TestBundle {
    pub fn new() -> Self {
        Self {
            default_style: kit_toml(Some("Default"), "", true),
            retro_style: kit_toml(
                Some("Retro"),
                "waveform = \"square\"\nattack = 0.002\ndecay = 0.0\nsustain = 1.0\nrelease = 0.02\ngain = 0.3\n",
                false,
            ),
            jazz: melody_midi(&[48, 52, 55, 60, 64, 67], 480),
            calm: note_midi(55, 480),
            pop: note_midi(62, 480),
            electro: note_midi(65, 480),
            menu: note_midi(67, 480),
            menu2: note_midi(71, 480),
            win: note_midi(72, 240),
            win2: note_midi(74, 360),
            pick_default: note_midi(76, 480),
            pick_retro: note_midi(79, 480),
            select_default: note_midi(84, 480),
        }
    }

    pub fn styles(&self) -> [StyleAsset<'_>; 2] {
        [
            StyleAsset {
                id: "default",
                toml: &self.default_style,
            },
            StyleAsset {
                id: "retro",
                toml: &self.retro_style,
            },
        ]
    }

    pub fn files(&self) -> [FileAsset<'_>; 11] {
        [
            FileAsset {
                path: "music/jazz_1.mid",
                bytes: &self.jazz,
            },
            FileAsset {
                path: "music/calm_1.mid",
                bytes: &self.calm,
            },
            FileAsset {
                path: "music/pop_1.mid",
                bytes: &self.pop,
            },
            FileAsset {
                path: "music/electro_1.mid",
                bytes: &self.electro,
            },
            FileAsset {
                path: "music/menu_1.mid",
                bytes: &self.menu,
            },
            FileAsset {
                path: "music/menu_2.mid",
                bytes: &self.menu2,
            },
            FileAsset {
                path: "win/drum_roll_1.mid",
                bytes: &self.win,
            },
            FileAsset {
                path: "win/trumpets_1.mid",
                bytes: &self.win2,
            },
            FileAsset {
                path: "default/card_pick.mid",
                bytes: &self.pick_default,
            },
            FileAsset {
                path: "retro/card_pick.mid",
                bytes: &self.pick_retro,
            },
            FileAsset {
                path: "default/menu_select.mid",
                bytes: &self.select_default,
            },
        ]
    }
}

pub fn settings_with(
    style: &str,
    master: u8,
    fades_on_win: bool,
    rules: &[(&str, bool, u8)],
) -> Settings {
    let mut map = BTreeMap::new();
    for &(tag, on, level) in rules {
        map.insert(tag.to_owned(), Rule { on, level });
    }
    Settings {
        style: style.to_owned(),
        master,
        fades_on_win,
        rules: map,
    }
}

pub fn load_with_manifest(
    manifest: &str,
    styles: &[StyleAsset<'_>],
    files: &[FileAsset<'_>],
    sample_rate: u32,
) -> Result<Library, LibraryError> {
    Library::load(
        &Assets {
            manifest,
            styles,
            files,
        },
        sample_rate,
    )
}

pub fn load_bundle(bundle: &TestBundle) -> Library {
    let styles = bundle.styles();
    let files = bundle.files();
    load_with_manifest(sample_manifest(), &styles, &files, RATE).expect("test bundle loads")
}
