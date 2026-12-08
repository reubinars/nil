//! Which of Settings' categories the page shows.

/// A Settings category: the side nav's items, top to bottom.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SettingsCategory {
    /// The output device, its capabilities and DoP.
    #[default]
    Audio,
    /// Music folders, rescan and the files that couldn't be read.
    Library,
    /// Each installed plugin.
    Plugins,
    /// The version, links, data folder and the motion override.
    About,
}

impl SettingsCategory {
    /// Every category, in the nav's order.
    pub const ALL: [SettingsCategory; 4] = [
        SettingsCategory::Audio,
        SettingsCategory::Library,
        SettingsCategory::Plugins,
        SettingsCategory::About,
    ];

    /// The category's name in the nav.
    pub fn label(self) -> &'static str {
        match self {
            SettingsCategory::Audio => "Audio",
            SettingsCategory::Library => "Library",
            SettingsCategory::Plugins => "Plugins",
            SettingsCategory::About => "About",
        }
    }

    fn index(self) -> usize {
        Self::ALL.iter().position(|c| *c == self).expect("listed")
    }

    /// The category below, wrapping from the last to the first.
    pub fn next(self) -> SettingsCategory {
        Self::ALL[(self.index() + 1) % Self::ALL.len()]
    }

    /// The category above, wrapping from the first to the last.
    pub fn previous(self) -> SettingsCategory {
        Self::ALL[(self.index() + Self::ALL.len() - 1) % Self::ALL.len()]
    }
}
