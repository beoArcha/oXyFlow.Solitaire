use std::path::{Path, PathBuf};

use super::super::error::MstError;
use super::super::render::render_at;
use super::super::{Command, parse_command};
use super::render::setup_render_fixture;
use super::write_file;

#[test]
fn parse_command_accepts_render_variants_and_rejects_bad_flags() {
    let args = |items: &[&str]| items.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    assert_eq!(
        parse_command(&args(&["render", "a.mst"])),
        Some(Command::Render {
            file: PathBuf::from("a.mst"),
            style: None,
        })
    );
    assert_eq!(
        parse_command(&args(&["render", "a.mst", "--style", "retro"])),
        Some(Command::Render {
            file: PathBuf::from("a.mst"),
            style: Some("retro".to_owned()),
        })
    );
    assert_eq!(
        parse_command(&args(&["render", "--style", "retro", "a.mst"])),
        Some(Command::Render {
            file: PathBuf::from("a.mst"),
            style: Some("retro".to_owned()),
        })
    );
    assert_eq!(parse_command(&args(&["render"])), None);
    assert_eq!(parse_command(&args(&["render", "--style", "retro"])), None);
    assert_eq!(parse_command(&args(&["render", "a.mst", "--bad"])), None);
}

#[test]
fn unknown_style_and_broken_sheet_fail_with_clear_errors() {
    let dir = setup_render_fixture("mst-render-errors");
    let good = "\
mst 1
title \"Good\"
kind effect
tags board move
tempo 120
parts lead
lead A4:8
";
    write_file(dir.path(), "assets/audio/default/good.mst", good.as_bytes());
    let err = render_at(
        dir.path(),
        Path::new("assets/audio/default/good.mst"),
        Some("missing"),
        false,
    )
    .unwrap_err();
    assert!(matches!(err, MstError::UnknownStyle { ref id, .. } if id == "missing"));

    let broken = "\
mst 1
title \"Broken\"
kind effect
tags board move
tempo 999
parts lead
lead A4:8
";
    write_file(
        dir.path(),
        "assets/audio/default/broken.mst",
        broken.as_bytes(),
    );
    let err = render_at(
        dir.path(),
        Path::new("assets/audio/default/broken.mst"),
        None,
        true,
    )
    .unwrap_err();
    assert!(matches!(err, MstError::Failed { count } if count >= 1));
    assert!(!dir.path().join("target/audio").exists());
}

#[test]
fn sheet_outside_assets_audio_renders_into_target_audio() {
    let dir = setup_render_fixture("mst-render-outside");
    let sheet = "\
mst 1
title \"Draft\"
kind effect
tags board move
tempo 120
parts lead
lead C5:8
";
    let outside = dir.path().join("scratch/draft.mst");
    write_file(dir.path(), "scratch/draft.mst", sheet.as_bytes());

    let report = render_at(dir.path(), &outside, None, true).unwrap();
    assert_eq!(report.styles.len(), 2);
    for item in &report.styles {
        assert!(item.wav_path.starts_with(dir.path().join("target/audio")));
        assert!(item.wav_path.is_file());
    }
    assert!(dir.path().join("target/audio/draft-default.wav").is_file());
    assert!(dir.path().join("target/audio/draft-retro.wav").is_file());
    assert!(!dir.path().join("scratch/draft-default.wav").exists());
}
