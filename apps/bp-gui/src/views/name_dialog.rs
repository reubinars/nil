//! A modal asking for a playlist name, with a confirm step before replacing one.

use egui::text::{CCursor, CCursorRange};
use egui::{Key, RichText, TextEdit};

use crate::playlists::sanitize;
use crate::theme::{DIALOG_ERROR_GAP, ERROR_TEXT};
use crate::views::dialog::{Dialog, field};

pub enum DialogEvent {
    Cancel,
    /// The name was changed, so an error shown for the last one no longer applies.
    Edited,
    /// The name as typed, trimmed.
    Submit(String),
}

pub struct NameDialog {
    title: String,
    ok: &'static str,
    name: String,
    /// Ask before submitting a name that `exists` reports as taken.
    confirm_replace: bool,
    asking: bool,
    focused: bool,
}

impl NameDialog {
    pub fn new(title: &str, ok: &'static str, name: &str, confirm_replace: bool) -> Self {
        NameDialog {
            title: title.to_owned(),
            ok,
            name: name.to_owned(),
            confirm_replace,
            asking: false,
            focused: false,
        }
    }

    /// The title it was made with, which tells one dialog from the next.
    pub fn title(&self) -> &str {
        &self.title
    }

    /// Draws the dialog, with `error` under the field. `exists` tells whether a
    /// playlist of that name is already there.
    pub fn show(
        &mut self,
        ctx: &egui::Context,
        error: Option<&str>,
        exists: impl Fn(&str) -> bool,
    ) -> Option<DialogEvent> {
        if self.asking {
            let shown = sanitize(self.name.trim());
            let answer = Dialog::new("name_dialog_replace", &self.title, "Replace")
                .destructive()
                .show(ctx, |ui| {
                    ui.label(format!("Replace \"{shown}\"?"));
                });
            return answer.map(|ok| {
                if ok {
                    DialogEvent::Submit(self.name.trim().to_owned())
                } else {
                    DialogEvent::Cancel
                }
            });
        }
        let mut edited = false;
        let mut enter = false;
        let can = !self.name.trim().is_empty();
        let title = self.title.clone();
        let answer = Dialog::new("name_dialog", &title, self.ok)
            .primary_enabled(can)
            .focus_body()
            .show(ctx, |ui| {
                let resp = field(ui, &mut self.name, "Playlist name");
                if !self.focused {
                    resp.request_focus();
                    // Select the name so typing replaces it.
                    if let Some(mut state) = TextEdit::load_state(ui.ctx(), resp.id) {
                        let end = CCursor::new(self.name.chars().count());
                        state
                            .cursor
                            .set_char_range(Some(CCursorRange::two(CCursor::new(0), end)));
                        state.store(ui.ctx(), resp.id);
                    }
                    self.focused = true;
                }
                edited = resp.changed();
                enter = resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
                if let Some(e) = error {
                    ui.add_space(DIALOG_ERROR_GAP);
                    ui.label(RichText::new(e).color(ERROR_TEXT));
                }
            });
        match answer {
            Some(false) => Some(DialogEvent::Cancel),
            Some(true) if can => self.submit(&exists),
            _ if enter && can => self.submit(&exists),
            _ if edited => Some(DialogEvent::Edited),
            _ => None,
        }
    }

    /// The event for pressing OK, or `None` after switching to the replace prompt.
    fn submit(&mut self, exists: &impl Fn(&str) -> bool) -> Option<DialogEvent> {
        let name = self.name.trim().to_owned();
        if self.confirm_replace && exists(&name) {
            self.asking = true;
            return None;
        }
        Some(DialogEvent::Submit(name))
    }
}
