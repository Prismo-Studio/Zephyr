//! Support for Steam's `zephyr %command%` launch option trick.
//!
//! When a game's Steam launch options start Zephyr, Steam passes its own
//! command line for the game as trailing arguments and counts Zephyr as the
//! running game. Launching through `steam -applaunch` is then ignored, so the
//! game has to be started from that command line instead.

use std::{path::Path, process::Command, sync::Mutex};

use tracing::info;

use crate::game::{self, Game};

struct SteamCommand {
    slug: String,
    args: Vec<String>,
}

static STEAM_COMMAND: Mutex<Option<SteamCommand>> = Mutex::new(None);

pub fn remember(game: Game, args: Vec<String>) {
    info!("{} was started by Steam with {:?}", game.slug, args);

    *STEAM_COMMAND.lock().unwrap() = Some(SteamCommand {
        slug: game.slug.to_string(),
        args,
    });
}

pub fn command_for(game: Game) -> Option<Command> {
    let guard = STEAM_COMMAND.lock().unwrap();
    let steam_command = guard.as_ref().filter(|cmd| cmd.slug == &*game.slug)?;
    let (program, args) = steam_command.args.split_first()?;

    let mut command = Command::new(program);
    command.args(args);

    // keeps the game from restarting itself through Steam when this runs from
    // an instance of Zephyr that Steam did not start
    if let Some(steam) = &game.platforms.steam {
        let id = steam.id.to_string();
        command.env("SteamAppId", &id).env("SteamGameId", &id);
    }

    Some(command)
}

/// Finds the game whose Steam install directory holds one of the paths in the
/// command line. On Linux the command starts with Steam's own wrappers and
/// Proton, so every argument is checked, not only the first.
pub fn find_game(args: &[String]) -> Option<Game> {
    let steam_dir = steamlocate::SteamDir::locate().ok()?;

    for library in steam_dir.libraries().ok()?.filter_map(Result::ok) {
        for app in library.apps().filter_map(Result::ok) {
            let app_dir = library.resolve_app_dir(&app);
            if !args.iter().any(|arg| is_inside(Path::new(arg), &app_dir)) {
                continue;
            }

            let game = game::list().find(|game| {
                game.platforms
                    .steam
                    .as_ref()
                    .is_some_and(|steam| steam.id == app.app_id)
            });

            if game.is_some() {
                return game;
            }
        }
    }

    None
}

fn is_inside(path: &Path, dir: &Path) -> bool {
    if cfg!(windows) {
        let normalize = |path: &Path| path.to_string_lossy().to_lowercase().replace('/', "\\");
        let dir = normalize(dir);
        normalize(path).starts_with(&format!("{}\\", dir.trim_end_matches('\\')))
    } else {
        path.starts_with(dir)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn path_inside_app_dir() {
        if cfg!(windows) {
            let dir = Path::new(r"C:\Steam\steamapps\common\PEAK");
            assert!(is_inside(
                Path::new(r"c:\steam\SteamApps\common\PEAK\PEAK.exe"),
                dir
            ));
            assert!(!is_inside(
                Path::new(r"C:\Steam\steamapps\common\PEAKS\PEAK.exe"),
                dir
            ));
        } else {
            let dir = Path::new("/home/a/.steam/steamapps/common/PEAK");
            assert!(is_inside(
                Path::new("/home/a/.steam/steamapps/common/PEAK/PEAK.exe"),
                dir
            ));
            assert!(!is_inside(Path::new("-force-vulkan"), dir));
        }
    }
}
