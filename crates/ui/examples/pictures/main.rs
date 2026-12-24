//! The app as pictures, drawn without a screen.
//!
//!     cargo run -p oi-ui --features fixture --example pictures -- --out <folder>
//!         [--only <state,state>] [--share <number>/<of>]
//!
//! Each picture is `<state>.<width>.<theme>.png`. `parts/` has the shared parts by themselves. To add a
//! state, add it to `states.rs`.
//!
//! It draws on one processor core. `--share 2/4` takes the second quarter of the pictures, so four of them
//! at once take all.
//!
//! `--measure` takes no pictures. It says how long sorting, filtering and drawing long lists take;
//! build it with `CARGO_PROFILE_DEV_OPT_LEVEL=3` for that.

#![expect(
    clippy::unwrap_used,
    clippy::panic,
    reason = "a state that cannot be reached should stop the tool"
)]

#[allow(dead_code, reason = "the headless tests use the rest")]
#[path = "../../tests/support/mod.rs"]
mod harness;
mod measure;
mod options;
mod parts;
mod states;
mod studio;

use options::Options;
use parts::part_shots;
use states::states;
use std::error::Error;
use std::fs::create_dir_all;
use std::panic::{AssertUnwindSafe, catch_unwind};
use studio::Studio;

/// The folder of the shared parts by themselves, and their name for `--only`.
const PARTS: &str = "parts";

fn main() -> Result<(), Box<dyn Error>> {
    let options = Options::parse(std::env::args().skip(1))?;
    if options.measure {
        measure::run(&Studio::new()?);
        return Ok(());
    }
    let shots: Vec<_> = states()
        .filter(|state| options.wants(state.name))
        .flat_map(|state| state.shots())
        .collect();
    if shots.is_empty() && !options.wants(PARTS) {
        return Err("no state has that name".into());
    }
    create_dir_all(&options.out)?;
    let studio = Studio::new()?;
    let mut unreachable = Vec::new();
    for shot in shots_of(&options, &shots) {
        let name = shot.name();
        println!("{name}");
        // The states after one that cannot be reached still get their pictures.
        let Ok(picture) = catch_unwind(AssertUnwindSafe(|| studio.shoot(shot))) else {
            unreachable.push(name);
            continue;
        };
        let picture = picture?;
        picture.save(options.out.join(format!("{name}.png")))?;
    }
    if options.wants(PARTS) {
        let folder = options.out.join(PARTS);
        create_dir_all(&folder)?;
        let parts: Vec<_> = part_shots().collect();
        for shot in shots_of(&options, &parts) {
            println!("{PARTS} {}", shot.name);
            let picture = studio.shoot_part(shot)?;
            picture.save(folder.join(format!("{}.png", shot.name)))?;
        }
    }
    if unreachable.is_empty() {
        Ok(())
    } else {
        Err(format!("cannot reach {}", unreachable.join(", ")).into())
    }
}

/// The ones that this process takes.
fn shots_of<'a, T>(options: &'a Options, all: &'a [T]) -> impl Iterator<Item = &'a T> {
    let own = all.iter().enumerate();
    own.filter(|(index, _)| options.takes(*index))
        .map(|(_, shot)| shot)
}
