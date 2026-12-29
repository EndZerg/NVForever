//! Shared, deliberately subdued visual tokens for Fallout Unfiltered native screens.
//! Values are working approximations of the approved HUD/Workbench references.
//! No changes to the stock engine palette or any game stats.
use bevy::prelude::*;

pub(crate) const INK: Color = Color::srgb(0.79, 0.61, 0.32);
pub(crate) const TRACK: Color = Color::srgba(0.79, 0.61, 0.32, 0.19);
pub(crate) const PANEL: Color = Color::srgba(0.035, 0.03, 0.022, 0.54);

/// Logical pixels at a 1080-line reference viewport, respecting the minimum legibility size.
pub(crate) fn hud_font_size(view_height: f32) -> f32 {
    (16.0 * view_height / 1080.0).max(8.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn font_size_tracks_view_height() {
        assert_eq!(hud_font_size(1080.0), 16.0);
        assert_eq!(hud_font_size(2160.0), 32.0);
        assert_eq!(hud_font_size(240.0), 8.0);
    }
}
