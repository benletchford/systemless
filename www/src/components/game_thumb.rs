use leptos::prelude::*;

use crate::catalogue::Game;
use crate::paths::optional_asset_path;

/// Renders a catalogue screenshot thumbnail.
///
/// Thumbnails load lazily unless `eager` is set, which callers reserve for
/// the cards likely to be visible on first paint.
#[component]
pub fn GameThumb(game: &'static Game, #[prop(optional)] eager: bool) -> impl IntoView {
    if let Some(src) = optional_asset_path(game.assets.screenshot_path) {
        view! {
            <img
                class="game-thumb"
                crossorigin="anonymous"
                src=src
                loading=if eager { "eager" } else { "lazy" }
                decoding="async"
                alt=format!("{} screenshot", game.title)
                draggable="false"
            />
        }
        .into_any()
    } else {
        view! {
            <span class="game-thumb game-thumb--placeholder" aria-hidden="true">
                <span class="game-thumb__placeholder-mark">"S"</span>
            </span>
        }
        .into_any()
    }
}
