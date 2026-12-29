//! The form to edit the settings.

use iced::{
    Element,
    widget::{Text, TextInput, column, row, text, text_input},
};
use inkferry_storage::Settings;

use super::{controls, style};
use crate::{app::Message, main_screen::MainMessage, texts::Texts};

#[derive(Debug, Clone)]
pub(crate) struct SettingsForm {
    saved: Settings,
    password: String,
    port: String,
}

impl SettingsForm {
    pub(crate) const FIRST_FIELD: &'static str = "password";

    pub(crate) fn new(settings: &Settings) -> Self {
        Self {
            saved: settings.clone(),
            password: settings.password.clone().unwrap_or_default(),
            port: settings.port.to_string(),
        }
    }

    pub(crate) fn view(&self, is_busy: bool, texts: &'static Texts) -> Element<'_, Message> {
        let close = Message::Main(MainMessage::CloseSettings);
        let (save, port_hint) = match self.parse() {
            None => (None, text(texts.port_error).style(text::danger)),
            Some(settings) if settings == self.saved => (
                Some(close.clone()),
                text(texts.port_hint).style(style::muted),
            ),
            Some(_) if is_busy => (None, text(texts.busy).style(text::warning)),
            Some(settings) => (
                Some(Message::ApplySettings(settings)),
                text(texts.port_hint).style(style::muted),
            ),
        };
        let password = text_input("", &self.password)
            .id(Self::FIRST_FIELD)
            .secure(true)
            .on_input(|password| {
                edit(Self {
                    password,
                    ..self.clone()
                })
            })
            .on_submit_maybe(save.clone());
        let port = text_input("", &self.port)
            .on_input(|port| {
                edit(Self {
                    port,
                    ..self.clone()
                })
            })
            .on_submit_maybe(save.clone());
        let fields = column![
            view_field(
                texts.password,
                password,
                text(texts.password_hint).style(style::muted),
            ),
            view_field(texts.port, port, port_hint),
        ];
        let actions = row![
            controls::text_button(texts.save)
                .style(style::primary)
                .on_press_maybe(save),
            controls::text_button(texts.cancel)
                .style(style::quiet)
                .on_press(close),
        ];
        controls::page(
            controls::heading(texts.settings),
            fields.spacing(style::LARGE).padding(style::LARGE),
            actions.spacing(style::SMALL),
        )
    }

    /// Returns `None` if the port is not valid.
    fn parse(&self) -> Option<Settings> {
        Some(Settings {
            port: self.port.trim().parse().ok().filter(|port| *port > 0)?,
            password: Some(self.password.clone()).filter(|password| !password.trim().is_empty()),
        })
    }
}

fn edit(form: SettingsForm) -> Message {
    Message::Main(MainMessage::EditSettings(form))
}

fn view_field<'a>(
    label: &'static str,
    input: TextInput<'a, Message>,
    hint: Text<'a>,
) -> Element<'a, Message> {
    column![
        text(label).font(style::BOLD),
        input.style(style::input).padding(style::INPUT_PADDING),
        hint.size(style::DETAIL_SIZE),
    ]
    .spacing(style::SMALL)
    .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_sensible_settings_can_be_saved() {
        let parse = |password: &str, port: &str| {
            let form = SettingsForm {
                saved: Settings::default(),
                password: password.to_owned(),
                port: port.to_owned(),
            };
            form.parse()
        };

        assert_eq!(
            parse(" ", " 9100 "),
            Some(Settings {
                port: 9100,
                password: None,
            })
        );
        assert_eq!(parse("", "0"), None);
        assert_eq!(parse("", "70000"), None);
    }
}
