//! The reference in `docs` must tell the truth about the game.

use std::path::Path;

use duat_bot::reference::reference;

fn docs() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs")
}

#[test]
fn the_reference_matches_the_tables() {
    let file = std::fs::read_to_string(docs().join("reference.md")).unwrap();
    assert!(file == reference(), "docs/reference.md is out of date, run `cargo reference`");
}

#[test]
fn every_picture_in_the_reference_exists() {
    let text = reference();
    let mut pictures =
        text.split("src=\"").skip(1).filter_map(|rest| rest.split('"').next()).peekable();
    assert!(pictures.peek().is_some());
    for picture in pictures {
        assert!(docs().join(picture).is_file(), "{picture} is missing, run scripts/render-art.sh");
    }
}
