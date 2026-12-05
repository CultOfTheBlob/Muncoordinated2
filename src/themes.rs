//! All the functionality related to themes

use strum::Display;

/// Contains every theme available in themes.scss
#[derive(Debug, Default, Display, Clone, Copy, PartialEq, Eq)]
pub enum Themes {
    /// https://github.com/nordtheme/nord
    #[default]
    #[strum(to_string = "nord")]
    Nord,
    #[strum(to_string = "kanagawa")]
    /// https://github.com/rebelot/kanagawa.nvim
    Kanagawa,
    #[strum(to_string = "gruvbox")]
    /// https://github.com/morhetz/gruvbox
    Gruvbox,
}

impl Themes {
    /// Every variant in this enum
    pub const ALL: &[Themes] = &[Themes::Nord, Themes::Kanagawa, Themes::Gruvbox];
}
