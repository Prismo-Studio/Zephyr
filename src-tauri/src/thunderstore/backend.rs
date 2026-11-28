use serde::{Deserialize, Serialize};

use super::{cache::MarkdownKind, VersionIdent};
use crate::game::Game;

/// Where a package listing comes from. Hexium serves the same API and package
/// format as Thunderstore, so its packages live in the same registry.
#[derive(
    Serialize, Deserialize, Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash,
)]
#[serde(rename_all = "lowercase")]
pub enum Backend {
    #[default]
    Thunderstore,
    Hexium,
}

impl Backend {
    pub fn all(game: Game) -> impl Iterator<Item = Backend> {
        [Backend::Thunderstore, Backend::Hexium]
            .into_iter()
            .filter(move |backend| backend.supports(game))
    }

    pub fn supports(self, game: Game) -> bool {
        match self {
            Backend::Thunderstore => true,
            Backend::Hexium => game.hexium,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Backend::Thunderstore => "Thunderstore",
            Backend::Hexium => "Hexium",
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Backend::Thunderstore => "thunderstore",
            Backend::Hexium => "hexium",
        }
    }

    pub fn index_url(self, game: Game) -> String {
        match self {
            Backend::Thunderstore => format!(
                "https://thunderstore.io/c/{}/api/v1/package-listing-index/",
                game.slug
            ),
            Backend::Hexium => format!(
                "https://{}.hexium.gg/api/v1/package-listing-index/",
                game.slug
            ),
        }
    }

    pub fn markdown_url(self, ident: &VersionIdent, kind: MarkdownKind) -> String {
        let host = match self {
            Backend::Thunderstore => "thunderstore.io",
            Backend::Hexium => "hexium.gg",
        };

        format!(
            "https://{host}/api/experimental/package/{}/{}/{}/{kind}/",
            ident.owner(),
            ident.name(),
            ident.version(),
        )
    }

    pub fn download_url(self, ident: &VersionIdent) -> String {
        match self {
            Backend::Thunderstore => {
                format!("https://thunderstore.io/package/download/{}", ident.path())
            }
            Backend::Hexium => format!(
                "https://cdn.hexium.gg/uploads/{}/{}/{}.zip",
                ident.owner(),
                ident.name(),
                ident.version()
            ),
        }
    }

    pub fn owner_url(self, game: Game, owner: &str) -> String {
        match self {
            Backend::Thunderstore => format!("https://thunderstore.io/c/{}/p/{owner}/", game.slug),
            Backend::Hexium => format!("https://{}.hexium.gg/teams/{owner}", game.slug),
        }
    }

    pub fn package_url(self, game: Game, owner: &str, name: &str) -> String {
        match self {
            Backend::Thunderstore => {
                format!("https://thunderstore.io/c/{}/p/{owner}/{name}/", game.slug)
            }
            Backend::Hexium => format!("https://{}.hexium.gg/mods/{owner}/{name}", game.slug),
        }
    }
}
