//! The app as pictures, drawn without a screen, and next to the React app's where there are some.
//!
//!     cargo run -p oi-ui --features fixture --example pictures -- --out <folder>
//!         [--references <folder>]   what `scripts/parity/shots.ts` made
//!         [--fonts <folder>]        other files for the app's fonts, under the same family names
//!         [--only <state,state>]
//!
//! `<state>.<width>.<theme>.png` is the app's. `compared/` has the reference, the app and what
//! differs in one picture, and `report.md` says how much. `--names` lists the states and stops.
//! `parts/` has the shared parts by themselves. To add a state, add it to `states.rs`.

#![expect(
    clippy::unwrap_used,
    clippy::panic,
    reason = "a state that cannot be reached should stop the tool"
)]

mod compare;
#[allow(dead_code, reason = "the headless tests use the rest")]
#[path = "../../tests/support/mod.rs"]
mod harness;
mod options;
mod parts;
mod report;
mod states;
mod studio;

use options::Options;
use parts::part_shots;
use report::Report;
use states::STATES;
use std::error::Error;
use std::fs::create_dir_all;
use studio::Studio;

/// The folder of the shared parts by themselves, and their name for `--only`.
const PARTS: &str = "parts";

fn main() -> Result<(), Box<dyn Error>> {
    let options = Options::parse(std::env::args().skip(1))?;
    if options.names {
        println!("{}", STATES.map(|state| state.name).join(","));
        return Ok(());
    }
    let shots: Vec<_> = STATES
        .iter()
        .filter(|state| options.wants(state.name))
        .flat_map(|state| state.shots())
        .collect();
    if shots.is_empty() && !options.wants(PARTS) {
        return Err("no state has that name".into());
    }
    create_dir_all(&options.out)?;
    let studio = Studio::new(options.fonts()?)?;
    let mut report = Report::new(&options.out, options.references.as_deref())?;
    for shot in &shots {
        let name = shot.name();
        println!("{name}");
        let picture = studio.shoot(shot)?;
        picture.save(options.out.join(format!("{name}.png")))?;
        report.add(name, &picture)?;
    }
    if options.wants(PARTS) {
        let folder = options.out.join(PARTS);
        create_dir_all(&folder)?;
        for shot in part_shots() {
            println!("{PARTS} {}", shot.name);
            let picture = studio.shoot_part(&shot)?;
            picture.save(folder.join(format!("{}.png", shot.name)))?;
        }
    }
    report.finish()
}
