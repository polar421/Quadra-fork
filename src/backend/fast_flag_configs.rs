use super::fast_flag_allowlist::Allowlist;
use super::fast_flag_catalog;
use crate::main_loop::{self, Source};
use crate::state::{AppState, FastFlags, GameFlags, change_summary, differences};
use std::cell::RefCell;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const HISTORY_DELAY: Duration = Duration::from_secs(2);
const PLACE_ID_ARGUMENT: &str = "placeId=";

thread_local! {
    static PENDING_HISTORY: RefCell<Option<Source>> = const { RefCell::new(None) };
}

pub fn initialize(state: &AppState) {
    state.follow_properties(&["fast-flags"], |state| {
        schedule_history(state.clone());
    });
}

fn schedule_history(state: AppState) {
    let previous = PENDING_HISTORY.with_borrow_mut(Option::take);
    if let Some(previous) = previous {
        previous.remove();
    }
    let pending = main_loop::timeout_once(HISTORY_DELAY, move || record_history(&state));
    PENDING_HISTORY.with_borrow_mut(|slot| *slot = Some(pending));
}

fn record_history(state: &AppState) {
    let flags = state.fast_flags();
    let mut configs = state.fast_flag_configs();
    if configs.history.is_empty() && flags.0.is_empty() {
        return;
    }
    if configs.latest().is_some_and(|latest| latest.flags == flags) {
        return;
    }
    let change = configs.latest().map_or_else(
        || "Starting point".to_owned(),
        |latest| change_summary(&differences(&latest.flags, &flags)),
    );
    configs.record(now(), change, &flags);
    state.set_fast_flag_configs(configs);
}

pub fn place_id_of(link: &str) -> Option<String> {
    let start = link.find(PLACE_ID_ARGUMENT)? + PLACE_ID_ARGUMENT.len();
    let place_id: String = link[start..]
        .chars()
        .take_while(char::is_ascii_digit)
        .collect();
    (!place_id.is_empty()).then_some(place_id)
}

pub fn for_launch(state: &AppState, link: Option<&str>) -> FastFlags {
    let flags = state.fast_flags();
    let Some(place_id) = link.and_then(place_id_of) else {
        return flags;
    };
    state
        .fast_flag_configs()
        .game(&place_id)
        .map_or(flags.clone(), |game| game.flags.clone())
}

pub fn save_game(state: &AppState, place_id: &str, game: &str) -> Result<(), String> {
    let place_id = place_id.trim();
    let place_id_looks_right = !place_id.is_empty()
        && place_id.len() <= 20
        && place_id.chars().all(|character| character.is_ascii_digit());
    if !place_id_looks_right {
        return Err("A place ID is the number in the game's address, like 920587237.".to_owned());
    }
    let mut configs = state.fast_flag_configs();
    configs.remember_game(GameFlags {
        place_id: place_id.to_owned(),
        game: game.trim().to_owned(),
        flags: state.fast_flags(),
    });
    state.set_fast_flag_configs(configs);
    Ok(())
}

pub fn apply_game(state: &AppState, place_id: &str) {
    if let Some(game) = state.fast_flag_configs().game(place_id) {
        state.set_fast_flags(game.flags.clone());
    }
}

pub fn forget_game(state: &AppState, place_id: &str) {
    let mut configs = state.fast_flag_configs();
    configs.forget_game(place_id);
    state.set_fast_flag_configs(configs);
}

pub fn restore(state: &AppState, index: usize) {
    if let Some(snapshot) = state.fast_flag_configs().snapshot(index) {
        state.set_fast_flags(snapshot.flags.clone());
    }
}

pub fn status_counts(flags: &FastFlags, allowlist: Option<&Allowlist>) -> (usize, usize, usize) {
    let mut functional = 0;
    let mut ignored = 0;
    let mut deprecated = 0;
    for name in flags.0.keys() {
        match fast_flag_catalog::support_of(name, allowlist) {
            fast_flag_catalog::Support::Allowed => functional += 1,
            fast_flag_catalog::Support::Ignored => ignored += 1,
            fast_flag_catalog::Support::Deprecated(_) => deprecated += 1,
            fast_flag_catalog::Support::Unchecked => functional += 1,
        }
    }
    (functional, ignored, deprecated)
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::{FastFlagConfigs, FastFlagValue};

    #[test]
    fn reads_the_place_id_out_of_a_game_link() {
        assert_eq!(
            place_id_of("roblox://experiences/start?placeId=920587237"),
            Some("920587237".to_owned())
        );
        assert_eq!(
            place_id_of("roblox://experiences/start?placeId=1&gameInstanceId=abc"),
            Some("1".to_owned())
        );
        assert_eq!(
            place_id_of("roblox-player:1+launchmode:play+placeId=4483381587"),
            Some("4483381587".to_owned())
        );
        assert_eq!(place_id_of("roblox://experiences/start?placeId="), None);
        assert_eq!(place_id_of("roblox://experiences/start?placeId=abc"), None);
        assert_eq!(place_id_of("roblox://experiences/start"), None);
    }

    #[test]
    fn a_saved_game_supplies_the_flags_for_its_launch() {
        let state = AppState::default();
        state.set_fast_flags(
            FastFlags::default().with("FFlagDebugSkyGray", Some(FastFlagValue::Toggle(true))),
        );
        state.set_fast_flag_configs(FastFlagConfigs::default());
        assert!(save_game(&state, "12", "Adopt Me").is_ok());
        state.set_fast_flags(
            FastFlags::default().with("FFlagDisableShadows", Some(FastFlagValue::Toggle(true))),
        );

        let game = for_launch(&state, Some("roblox://experiences/start?placeId=12"));
        let home = for_launch(&state, None);

        assert_eq!(
            game.get("FFlagDebugSkyGray"),
            Some(FastFlagValue::Toggle(true))
        );
        assert_eq!(game.get("FFlagDisableShadows"), None);
        assert_eq!(
            home.get("FFlagDisableShadows"),
            Some(FastFlagValue::Toggle(true))
        );
    }

    #[test]
    fn rejects_a_place_id_that_is_not_a_number() {
        let state = AppState::default();
        state.set_fast_flag_configs(FastFlagConfigs::default());

        assert!(save_game(&state, "adopt me", "Adopt Me").is_err());
        assert!(state.fast_flag_configs().games.is_empty());
    }

    #[test]
    fn counts_what_the_client_still_reads() {
        let flags = FastFlags::default()
            .with("FFlagDebugSkyGray", Some(FastFlagValue::Toggle(true)))
            .with(
                "DFIntTaskSchedulerTargetFps",
                Some(FastFlagValue::Number(144)),
            )
            .with("FFlagDisablePostFx", Some(FastFlagValue::Toggle(true)));
        let allowlist = Allowlist {
            allowed: ["FFlagDebugSkyGray".to_owned()].into_iter().collect(),
            dropped: Default::default(),
            checked_at: 1,
        };

        assert_eq!(status_counts(&flags, Some(&allowlist)), (1, 1, 1));
    }
}
