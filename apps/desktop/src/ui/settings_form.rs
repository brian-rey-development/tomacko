//! The settings while they are being edited.

use iced::{
    Element,
    widget::{Text, TextInput, column, row, text, text_input},
};
use inkferry_storage::Settings;

use super::{
    controls,
    icon::Icon,
    style::{self, Tone},
};
use crate::{app::Message, desk::DeskMessage, texts::Texts};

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
        let close = Message::Desk(DeskMessage::CloseSettings);
        let (save, port_hint) = match self.parse() {
            None => (
                None,
                text(texts.port_error).style(|theme| Tone::Danger.text(theme)),
            ),
            Some(settings) if settings == self.saved => (
                Some(close.clone()),
                text(texts.port_hint).style(style::muted),
            ),
            Some(_) if is_busy => (
                None,
                text(texts.busy).style(|theme| Tone::Warning.text(theme)),
            ),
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
            field(
                Icon::Lock,
                texts.password,
                password,
                text(texts.password_hint).style(style::muted)
            ),
            field(Icon::Port, texts.port, port, port_hint),
        ];
        let actions = row![
            controls::primary_button(Icon::Check, texts.save).on_press_maybe(save),
            controls::secondary_button(Icon::Cross, texts.cancel).on_press(close),
        ];
        column![
            controls::title(texts.settings),
            controls::card(fields.spacing(style::LARGE)).padding(style::CARD_PADDING),
            actions.spacing(style::MEDIUM),
        ]
        .spacing(style::LARGE)
        .into()
    }

    /// The settings, if what was typed makes sense.
    fn parse(&self) -> Option<Settings> {
        Some(Settings {
            port: self.port.trim().parse().ok().filter(|port| *port > 0)?,
            password: Some(self.password.clone()).filter(|password| !password.trim().is_empty()),
        })
    }
}

fn edit(form: SettingsForm) -> Message {
    Message::Desk(DeskMessage::EditSettings(form))
}

fn field<'a>(
    icon: Icon,
    label: &'static str,
    input: TextInput<'a, Message>,
    hint: Text<'a>,
) -> Element<'a, Message> {
    column![
        controls::labeled(icon, text(label).font(style::BOLD)),
        input.style(style::input).padding(style::MEDIUM),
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
