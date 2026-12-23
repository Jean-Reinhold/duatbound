//! Writes `docs/reference.md` from the tables of the game.
//!
//! ```sh
//! cargo reference
//! ```

use std::io::Result;
use std::path::Path;

fn main() -> Result<()> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/reference.md");
    std::fs::write(path, duat_bot::reference::reference())
}
