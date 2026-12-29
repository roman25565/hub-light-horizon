//! Hub Light: turns on Horizon's own Dynamic lights (Video Settings) once per game folder.
//!
//! The first client tick looks for a marker file of this mod. Without one, the mixin
//! (`mixins/enable_once.rs`) switches the setting on in the next frame drawn in a world and saves
//! it, and the marker is written. From then on the setting is the player's: the mod never touches
//! it again, so switching it off lasts.
use std::sync::atomic::{AtomicU8, Ordering};

use mod_api::{ClientHost, ClientTickPostEvent, ConfigPath, Hooks};

/// In `horizon-mod-data/hub_light/`.
const MARKER: &str = "applied";

/// The marker has not been looked for yet.
const START: u8 = 0;
/// No marker: the next frame in a world switches the setting on.
const REQUESTED: u8 = 1;
/// The setting is on; the marker is still to be written.
const APPLIED: u8 = 2;
/// Nothing more to do.
const DONE: u8 = 3;

static STATE: AtomicU8 = AtomicU8::new(START);

fn take(state: &AtomicU8) -> bool {
    state
        .compare_exchange(REQUESTED, APPLIED, Ordering::Relaxed, Ordering::Relaxed)
        .is_ok()
}

/// For the mixin: true once, when the setting is to be switched on.
pub fn take_request() -> bool {
    take(&STATE)
}

/// What follows the look for the marker. A folder that can't be read counts as done: better no
/// light than overriding the player's choice at every start.
fn after_look<E>(marker: Result<bool, E>) -> u8 {
    match marker {
        Ok(false) => REQUESTED,
        Ok(true) | Err(_) => DONE,
    }
}

#[derive(Default)]
struct Mod;

#[mod_api::horizon_mod]
impl Hooks for Mod {
    fn client_tick_post(&self, host: &mut dyn ClientHost, _: &mut ClientTickPostEvent) {
        let state = STATE.load(Ordering::Relaxed);
        if state != START && state != APPLIED {
            return;
        }
        let Ok(marker) = ConfigPath::new(MARKER) else { return };
        let files = host.data_files();
        if state == START {
            let found = files.stat(&marker).map(|stat| stat.is_some());
            STATE.store(after_look(found), Ordering::Relaxed);
        } else {
            let _ = files.write(&marker, b"Dynamic lights were switched on once.\n");
            STATE.store(DONE, Ordering::Relaxed);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_missing_marker_asks_for_the_light() {
        assert_eq!(after_look::<()>(Ok(false)), REQUESTED);
        assert_eq!(after_look::<()>(Ok(true)), DONE);
        assert_eq!(after_look(Err("unreadable")), DONE);
    }

    #[test]
    fn the_light_is_asked_for_once() {
        let state = AtomicU8::new(REQUESTED);
        assert!(take(&state));
        assert_eq!(state.load(Ordering::Relaxed), APPLIED);
        assert!(!take(&state));
    }

    #[test]
    fn nothing_is_switched_before_the_look_or_after_the_end() {
        for at in [START, APPLIED, DONE] {
            let state = AtomicU8::new(at);
            assert!(!take(&state));
            assert_eq!(state.load(Ordering::Relaxed), at);
        }
    }
}
