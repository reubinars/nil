//! The device list that opens from the bar's device button: whether it is open, its
//! Data, and what its button and rows do.

use crate::backend::PlayerCommand;
use crate::fmt::signal_path;
use crate::state::nav::Page;
use crate::state::now_playing::Badge;
use crate::views::device_list::{DeviceListAction, DeviceListData, OutputPath};

use super::Model;

impl Model {
    /// The device list's Data; `None` while it is closed.
    pub fn device_list_data(&self) -> Option<DeviceListData<'_>> {
        self.device_list_open.then(|| DeviceListData {
            size_class: self.size_class,
            devices: &self.devices,
            selected: self.selected_device.as_ref(),
            output: self.output_path(),
        })
    }

    /// The loaded track's way to the output, for the device list.
    fn output_path(&self) -> Option<OutputPath> {
        let np = &self.now_playing;
        let item = np.current_item()?;
        let device = self.selected_name().unwrap_or("No device");
        let badge = match np.badge {
            Badge::BitPerfect => Some("Bit-perfect"),
            Badge::NotBitPerfect { .. } => Some("Not bit-perfect"),
            Badge::Opening | Badge::Idle => None,
        };
        Some(OutputPath {
            badge,
            path: signal_path(np, item, device),
            underruns: np.underruns,
        })
    }

    /// The device button opens the list or closes it.
    pub(super) fn device_button(&mut self) {
        self.device_list_open = !self.device_list_open;
        // The engine relists on hot-plug notifications; listing again here covers a
        // backend that could not register for them.
        if self.device_list_open {
            self.send(PlayerCommand::RefreshDevices);
        }
    }

    /// Applies what the device list reported; either choice closes it.
    pub(super) fn device_list_action(&mut self, action: DeviceListAction) {
        self.device_list_open = false;
        match action {
            DeviceListAction::Select(id) => self.select_device(id),
            DeviceListAction::Capabilities => self.open(Page::Settings),
        }
    }
}

#[cfg(test)]
mod tests {
    use bp_core::DeviceId;

    use crate::backend::PlayerCommand;
    use crate::backend::mock_player::demo_devices;
    use crate::model::AppAction;
    use crate::model::test_support::{Setup, playing, setup};
    use crate::state::nav::Page;
    use crate::views::device_list::DeviceListAction;

    fn device_list_open(s: &Setup) -> bool {
        s.model.device_list_data().is_some()
    }

    #[test]
    fn the_device_button_opens_the_device_list_and_relists_the_devices() {
        let mut s = setup();
        assert!(!device_list_open(&s));
        s.act(AppAction::DeviceButton);
        assert!(device_list_open(&s));
        assert_eq!(s.last_sent(), Some(PlayerCommand::RefreshDevices));
        let data = s.model.device_list_data().unwrap();
        assert_eq!(data.devices.len(), demo_devices().len());
    }

    #[test]
    fn the_device_button_closes_an_open_device_list() {
        let mut s = setup();
        s.act(AppAction::DeviceButton);
        let sent = s.player.sent().len();
        s.act(AppAction::DeviceButton);
        assert!(!device_list_open(&s));
        assert_eq!(s.player.sent().len(), sent, "closing relists nothing");
    }

    #[test]
    fn a_device_list_that_closed_itself_stays_closed() {
        let mut s = setup();
        s.act(AppAction::DeviceButton);
        s.act(AppAction::DeviceListClosed);
        assert!(!device_list_open(&s));
    }

    #[test]
    fn picking_a_device_in_the_list_selects_it_and_closes_the_list() {
        let mut s = setup();
        let b = DeviceId("dac-b".into());
        s.act(AppAction::DeviceButton);
        s.act(AppAction::DeviceList(DeviceListAction::Select(b.clone())));
        assert!(!device_list_open(&s));
        assert!(
            s.player
                .sent()
                .contains(&PlayerCommand::SelectDevice { id: b.clone() })
        );
        assert_eq!(s.model.selected_device, Some(b));
    }

    #[test]
    fn capabilities_in_the_device_list_opens_settings_and_closes_the_list() {
        let mut s = setup();
        s.act(AppAction::DeviceButton);
        s.act(AppAction::DeviceList(DeviceListAction::Capabilities));
        assert!(!device_list_open(&s));
        assert_eq!(*s.model.nav().current(), Page::Settings);
    }

    #[test]
    fn the_device_list_shows_the_output_path_only_while_a_track_is_loaded() {
        let mut s = setup();
        s.act(AppAction::DeviceButton);
        assert_eq!(s.model.device_list_data().unwrap().output, None);

        let mut s = playing();
        s.model.now_playing.underruns = 3;
        s.act(AppAction::DeviceButton);
        let output = s.model.device_list_data().unwrap().output.unwrap();
        let device = s.model.selected_name().unwrap().to_owned();
        assert!(
            output.path.contains(&format!("▸ {device}")),
            "{}",
            output.path
        );
        assert!(output.path.contains("▸ Exclusive"), "{}", output.path);
        assert_eq!(output.underruns, 3);
    }
}
