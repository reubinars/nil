//! The Settings page and the empty Albums page: their Data and their actions.

use std::path::{Path, PathBuf};

use crate::backend::{PlayerCommand, ScanStatus};
use crate::plugins::panel::Place;
use crate::state::caps_table::cap_table;
use crate::views::settings::{LibraryData, SettingsAction, SettingsData};

use super::Model;

/// The unreadable files Settings lists, with the scan status and library revision they
/// were read for.
pub(super) struct Unreadable {
    scan: ScanStatus,
    revision: u64,
    files: Vec<(PathBuf, String)>,
}

impl Unreadable {
    /// Nothing read yet.
    pub(super) fn none() -> Self {
        Unreadable {
            scan: ScanStatus::Idle,
            revision: 0,
            files: Vec::new(),
        }
    }
}

impl Model {
    /// The Settings page's Data: the page's own, and its Library card's.
    pub fn settings_data(&mut self) -> (SettingsData<'_>, LibraryData<'_>) {
        self.caps_table = self.selected_caps.as_ref().map(cap_table);
        let scan = self.library.scan_status();
        let revision = self.library.revision();
        if (&self.unreadable.scan, self.unreadable.revision) != (&scan, revision) {
            let files = match scan {
                ScanStatus::Done { unreadable } if unreadable > 0 => self.library.unreadable(),
                _ => Vec::new(),
            };
            self.unreadable = Unreadable {
                scan: scan.clone(),
                revision,
                files,
            };
        }
        let data = SettingsData {
            size_class: self.size_class,
            devices: &self.devices,
            selected: self.selected_device.as_ref(),
            table: self.caps_table.as_ref(),
            home: &self.home.root,
            home_note: self.home.fallback_reason.as_deref(),
            logs_dir: &self.logs_dir,
            plugins: &self.plugin_infos,
            plugin_error: self
                .plugin_error
                .as_ref()
                .map(|(folder, message)| (folder.as_str(), message.as_str())),
            plugin_panels: &self.settings_panels,
            category: self.settings_category,
            motion_off: self.motion_off(),
        };
        let library = LibraryData {
            folders: self.library.folders(),
            scan,
            unreadable: &self.unreadable.files,
        };
        (data, library)
    }

    pub(super) fn settings_action(&mut self, action: SettingsAction) {
        match action {
            SettingsAction::Category(category) => self.settings_category = category,
            SettingsAction::SetMotionOff(off) => {
                self.prefs.motion_off = Some(off);
                self.save_prefs();
            }
            SettingsAction::AddFolder => self.add_folder(),
            SettingsAction::Rescan => {
                self.library.rescan();
                self.library_changed = true;
            }
            SettingsAction::RemoveFolder(folder) => {
                self.library.remove_folder(&folder);
                self.library_changed = true;
            }
            SettingsAction::SelectDevice(id) => self.select_device(id),
            SettingsAction::Reprobe(id) => self.send(PlayerCommand::Reprobe { id }),
            SettingsAction::SetDop { id, enabled } => {
                self.send(PlayerCommand::SetDop { id, enabled });
            }
            SettingsAction::PluginEnable { .. }
            | SettingsAction::PluginRestart(_)
            | SettingsAction::OpenFolder(_)
            | SettingsAction::OpenFile(_) => self.plugin_action(action),
            SettingsAction::PanelEvent { folder, params } => {
                self.panel_event(&folder, Place::Settings, params);
            }
        }
    }

    /// Applies a Settings plugin action. With no host only the error is cleared, and the
    /// action is kept for [`Model::unhosted_plugin_actions`].
    fn plugin_action(&mut self, action: SettingsAction) {
        // An error stays on its plugin's row until the next action.
        self.plugin_error = None;
        if self.plugins.is_none() {
            self.unhosted_plugin_actions.push(action.clone());
        }
        match (&mut self.plugins, &action) {
            (Some(host), SettingsAction::PluginEnable { folder, on }) => {
                if let Err(e) = host.set_enabled(folder, *on) {
                    tracing::warn!("cannot save the consent for {folder}: {e}");
                    self.plugin_error =
                        Some((folder.clone(), format!("Couldn't save the change: {e}")));
                }
            }
            (Some(host), SettingsAction::PluginRestart(folder)) => host.restart(folder),
            (_, SettingsAction::OpenFolder(p) | SettingsAction::OpenFile(p)) => {
                self.open_external(p);
            }
            _ => {}
        }
    }

    /// Opens a folder or file in Explorer without waiting for it. Does nothing off
    /// Windows, and without a plugin host (tests, which record the action instead).
    fn open_external(&self, path: &Path) {
        #[cfg(windows)]
        if self.plugins.is_some() {
            // The child is dropped unwaited.
            let _ = std::process::Command::new("explorer.exe").arg(path).spawn();
        }
        #[cfg(not(windows))]
        let _ = path;
    }

    /// Whether motion is off: the Animation effects switch, or else Windows' setting.
    pub fn motion_off(&self) -> bool {
        self.prefs.motion_off.unwrap_or(self.system_motion_off)
    }

    /// Windows' animation setting: `true` when animations are off.
    pub fn set_system_motion_off(&mut self, off: bool) {
        self.system_motion_off = off;
    }

    /// Whether the library has no music folder: the empty Albums page is then drawn in
    /// place of every page, to offer Add music folder.
    pub fn no_music_folders(&self) -> bool {
        self.library.folders().is_empty()
    }

    /// Opens the folder picker and adds the folder picked, which starts a scan.
    pub(super) fn add_folder(&mut self) {
        if let Some(folder) = (self.pick_folder)() {
            self.library.add_folder(folder);
            self.library_changed = true;
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use bp_core::DeviceId;

    use crate::backend::{LibrarySource, PlayerCommand, ScanStatus};
    use crate::model::AppAction;
    use crate::model::test_support::{setup, setup_picking};
    use crate::state::settings_category::SettingsCategory;
    use crate::views::settings::SettingsAction;

    #[test]
    fn settings_open_at_audio_and_keep_the_chosen_category() {
        let mut s = setup();
        assert_eq!(s.model.settings_data().0.category, SettingsCategory::Audio);
        s.act(AppAction::Settings(SettingsAction::Category(
            SettingsCategory::Plugins,
        )));
        assert_eq!(
            s.model.settings_data().0.category,
            SettingsCategory::Plugins
        );
    }

    #[test]
    fn categories_step_down_and_up_and_wrap() {
        use SettingsCategory::*;
        assert_eq!(Audio.next(), Library);
        assert_eq!(Library.next(), Plugins);
        assert_eq!(Plugins.next(), About);
        assert_eq!(About.next(), Audio);
        assert_eq!(Audio.previous(), About);
        assert_eq!(Plugins.previous(), Library);
    }

    #[test]
    fn adding_a_folder_in_settings_adds_the_picked_folder() {
        let mut s = setup_picking(&[], Some(PathBuf::from("/more")));
        s.act(AppAction::Settings(SettingsAction::AddFolder));
        let music = s.dir.path().join("music");
        assert_eq!(s.library.folders(), [music, PathBuf::from("/more")]);
        assert!(s.model.library_changed);
    }

    #[test]
    fn a_cancelled_folder_picker_adds_nothing() {
        let mut s = setup_picking(&[], None);
        s.act(AppAction::Settings(SettingsAction::AddFolder));
        assert_eq!(s.library.folders(), [s.dir.path().join("music")]);
        assert!(!s.model.library_changed);
    }

    #[test]
    fn rescan_in_settings_rescans_the_library() {
        let mut s = setup();
        s.act(AppAction::Settings(SettingsAction::Rescan));
        assert_eq!(s.library.rescan_count(), 1);
        assert!(s.model.library_changed);
    }

    #[test]
    fn removing_a_folder_in_settings_removes_it_from_the_library() {
        let mut s = setup();
        let music = s.dir.path().join("music");
        s.act(AppAction::Settings(SettingsAction::RemoveFolder(music)));
        assert!(s.library.folders().is_empty());
        assert!(s.model.library_changed);
    }

    #[test]
    fn the_empty_albums_page_adds_the_picked_folder() {
        let mut s = setup_picking(&[], Some(PathBuf::from("/more")));
        let music = s.dir.path().join("music");
        s.act(AppAction::Settings(SettingsAction::RemoveFolder(music)));
        s.model.library_changed = false;
        s.act(AppAction::AddFolder);
        assert_eq!(s.library.folders(), [PathBuf::from("/more")]);
        assert!(s.model.library_changed);
    }

    #[test]
    fn device_actions_in_settings_go_to_the_player() {
        let mut s = setup();
        let b = DeviceId("dac-b".into());
        s.act(AppAction::Settings(SettingsAction::SelectDevice(b.clone())));
        assert!(
            s.player
                .sent()
                .contains(&PlayerCommand::SelectDevice { id: b.clone() })
        );
        assert_eq!(s.model.selected_device, Some(b.clone()));
        s.act(AppAction::Settings(SettingsAction::Reprobe(b.clone())));
        assert_eq!(
            s.last_sent(),
            Some(PlayerCommand::Reprobe { id: b.clone() })
        );
        s.act(AppAction::Settings(SettingsAction::SetDop {
            id: b.clone(),
            enabled: false,
        }));
        assert_eq!(
            s.last_sent(),
            Some(PlayerCommand::SetDop {
                id: b,
                enabled: false
            })
        );
    }

    #[test]
    fn a_plugin_action_in_settings_clears_the_last_plugin_error() {
        let mut s = setup();
        s.model.plugin_error = Some(("dj".into(), "Couldn't save the change".into()));
        s.act(AppAction::Settings(SettingsAction::PluginRestart(
            "dj".into(),
        )));
        assert_eq!(s.model.plugin_error, None);
    }

    #[test]
    fn settings_data_shows_the_folders_the_scan_and_the_unreadable_files() {
        let mut s = setup();
        let bad = vec![(PathBuf::from("/m/bad.flac"), "not a FLAC file".to_owned())];
        s.library
            .set_scan_status(ScanStatus::Done { unreadable: 1 });
        s.library.set_unreadable(bad.clone());
        let music = s.dir.path().join("music");
        let (data, library) = s.model.settings_data();
        assert_eq!(data.selected, Some(&DeviceId("dac-a".into())));
        assert!(data.table.is_some());
        assert_eq!(library.folders, [music]);
        assert_eq!(library.scan, ScanStatus::Done { unreadable: 1 });
        assert_eq!(library.unreadable, bad);
        assert!(!s.model.library_changed, "showing the page changes nothing");
        assert_eq!(s.library.rescan_count(), 0);
    }

    #[test]
    fn settings_data_reads_the_unreadable_files_again_after_a_scan() {
        let mut s = setup();
        s.library
            .set_scan_status(ScanStatus::Done { unreadable: 1 });
        s.library
            .set_unreadable(vec![(PathBuf::from("/m/a.flac"), "bad".into())]);
        s.model.settings_data();
        s.library
            .set_scan_status(ScanStatus::Scanning { done: 0, total: 2 });
        assert!(s.model.settings_data().1.unreadable.is_empty());
        let after = vec![(PathBuf::from("/m/b.flac"), "bad".to_owned())];
        s.library.set_unreadable(after.clone());
        s.library
            .set_scan_status(ScanStatus::Done { unreadable: 1 });
        assert_eq!(s.model.settings_data().1.unreadable, after);
    }

    #[test]
    fn with_no_host_settings_plugin_actions_are_kept_and_others_are_not() {
        let mut s = setup();
        let open = SettingsAction::OpenFolder(PathBuf::from("/nil"));
        s.act(AppAction::Settings(open.clone()));
        s.act(AppAction::Settings(SettingsAction::Rescan));
        s.act(AppAction::Settings(SettingsAction::PanelEvent {
            folder: "dj".into(),
            params: serde_json::json!({"id": "save"}),
        }));
        assert_eq!(s.model.unhosted_plugin_actions(), [open]);
    }

    #[test]
    fn the_empty_albums_page_shows_until_a_music_folder_is_added() {
        let mut s = setup_picking(&[], Some(PathBuf::from("/more")));
        assert!(!s.model.no_music_folders());
        let music = s.dir.path().join("music");
        s.act(AppAction::Settings(SettingsAction::RemoveFolder(music)));
        assert!(s.model.no_music_folders());
        s.act(AppAction::AddFolder);
        assert!(!s.model.no_music_folders());
    }
}
