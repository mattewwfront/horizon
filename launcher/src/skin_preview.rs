//! Pure helpers for the offline player's skin preview: file stamping and skin texture selection.
use horizon_launcher::skins::{self, Model};
use std::path::Path;
use std::sync::Arc;
use std::time::UNIX_EPOCH;

/// A stamp of a file's size and modification time, used to invalidate the 3D preview.
pub fn file_stamp(path: &Path) -> String {
    match std::fs::metadata(path) {
        Ok(meta) => {
            let time = meta
                .modified()
                .ok()
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map(|d| format!("{}.{}", d.as_secs(), d.subsec_nanos()))
                .unwrap_or_default();
            format!("{}:{time}", meta.len())
        }
        Err(_) => String::new(),
    }
}

/// The skin the preview shows: the player's own file when imported, else Steve or Alex's default
/// skin from the prepared game files, else a neutral figure.
pub fn preview_skin(
    look: &skins::Look,
    skin: &Path,
    resources: &Path,
) -> Arc<horizon_cosmetics::Texture> {
    let custom = if look.skin {
        std::fs::read(skin)
            .ok()
            .and_then(|bytes| skins::preview_texture(&bytes))
    } else {
        None
    };
    let default = || {
        let file = match look.model {
            Model::Classic => "wide/steve.png",
            Model::Slim => "slim/alex.png",
        };
        std::fs::read(
            resources
                .join("assets/minecraft/textures/entity/player")
                .join(file),
        )
        .ok()
        .and_then(|bytes| skins::preview_texture(&bytes))
    };
    Arc::new(
        custom
            .or_else(default)
            .unwrap_or_else(skins::fallback_texture),
    )
}
