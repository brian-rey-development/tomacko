//! The life of the application: starting, restarting and closing.

use std::{mem, path::PathBuf, sync::Arc};

use iced::{
    Element, Event, Subscription, Task, Theme, event,
    keyboard::{self, Key, key},
    system, theme,
    widget::operation,
    window,
};
use inkferry_engine::{Engine, EngineConfig, EngineError};
use inkferry_storage::{Location, QueueFile, Settings};

use crate::{
    desk::{Desk, DeskMessage},
    texts::Texts,
    ui,
};

pub(crate) struct App {
    texts: &'static Texts,
    theme: Theme,
    stage: Stage,
}

pub(crate) enum Stage {
    /// Keeps the files that are dropped in the meantime.
    Starting(Vec<PathBuf>),
    Running(Box<Desk>),
    Closing,
    Failed(Arc<EngineError>),
}

#[derive(Debug, Clone)]
pub(crate) enum Message {
    Start,
    Started(Result<Started, Arc<EngineError>>),
    Desk(DeskMessage),
    ApplySettings(Settings),
    SystemThemeChanged(theme::Mode),
    FocusNext,
    FocusPrevious,
    CloseRequested,
}

#[derive(Debug, Clone)]
pub(crate) struct Started {
    pub(crate) engine: Arc<Engine>,
    pub(crate) settings: Settings,
}

impl App {
    pub(crate) fn new() -> (Self, Task<Message>) {
        let app = Self {
            texts: Texts::of_system(),
            theme: ui::theme(theme::Mode::None),
            stage: Stage::Starting(Vec::new()),
        };
        let detect_theme = system::theme().map(Message::SystemThemeChanged);
        (app, Task::batch([launch(start(None)), detect_theme]))
    }

    pub(crate) fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Start => {
                self.stage = Stage::Starting(Vec::new());
                launch(start(None))
            }
            Message::Started(outcome) => self.finish_starting(outcome),
            Message::Desk(message) => self.update_desk(message),
            Message::ApplySettings(settings) => self.restart(settings),
            Message::SystemThemeChanged(mode) => {
                self.theme = ui::theme(mode);
                Task::none()
            }
            Message::FocusNext => operation::focus_next(),
            Message::FocusPrevious => operation::focus_previous(),
            Message::CloseRequested => self.close(),
        }
    }

    pub(crate) fn view(&self) -> Element<'_, Message> {
        ui::view(&self.stage, self.texts)
    }

    pub(crate) fn theme(&self) -> Theme {
        self.theme.clone()
    }

    #[expect(clippy::unused_self, reason = "iced dictates the signature")]
    pub(crate) fn subscription(&self) -> Subscription<Message> {
        Subscription::batch([
            system::theme_changes().map(Message::SystemThemeChanged),
            event::listen_with(|event, _, _| match event {
                Event::Window(window::Event::CloseRequested) => Some(Message::CloseRequested),
                Event::Window(event) => DeskMessage::from_window(event).map(Message::Desk),
                Event::Keyboard(keyboard::Event::KeyPressed {
                    key: Key::Named(key),
                    modifiers,
                    ..
                }) => match key {
                    key::Named::Escape => Some(Message::Desk(DeskMessage::CloseSettings)),
                    key::Named::Tab if modifiers.shift() => Some(Message::FocusPrevious),
                    key::Named::Tab => Some(Message::FocusNext),
                    _ => None,
                },
                _ => None,
            }),
        ])
    }

    fn finish_starting(&mut self, outcome: Result<Started, Arc<EngineError>>) -> Task<Message> {
        let early_files = match &mut self.stage {
            Stage::Starting(files) => mem::take(files),
            // The window was closed in the meantime.
            _ => return exit_after(outcome.ok().map(|started| started.engine)),
        };
        match outcome {
            Ok(started) => {
                let (mut desk, changes) = Desk::new(started);
                let adding = desk.update(DeskMessage::Add(early_files));
                self.stage = Stage::Running(Box::new(desk));
                Task::batch([changes, adding]).map(Message::Desk)
            }
            Err(error) => {
                self.stage = Stage::Failed(error);
                Task::none()
            }
        }
    }

    fn update_desk(&mut self, message: DeskMessage) -> Task<Message> {
        match (&mut self.stage, message) {
            (Stage::Running(desk), message) => return desk.update(message).map(Message::Desk),
            (Stage::Starting(files), DeskMessage::Add(paths)) => files.extend(paths),
            _ => {}
        }
        Task::none()
    }

    fn restart(&mut self, settings: Settings) -> Task<Message> {
        match mem::replace(&mut self.stage, Stage::Starting(Vec::new())) {
            Stage::Running(desk) => {
                let engine = desk.into_engine();
                launch(async move {
                    stop(engine).await;
                    start(Some(settings)).await
                })
            }
            stage => {
                self.stage = stage;
                Task::none()
            }
        }
    }

    fn close(&mut self) -> Task<Message> {
        match mem::replace(&mut self.stage, Stage::Closing) {
            Stage::Running(desk) => exit_after(Some(desk.into_engine())),
            // It exits as soon as it finishes starting.
            Stage::Starting(_) => Task::none(),
            // Asking twice means not wanting to wait.
            Stage::Closing | Stage::Failed(_) => iced::exit(),
        }
    }
}

fn launch(
    start: impl Future<Output = Result<Started, EngineError>> + Send + 'static,
) -> Task<Message> {
    Task::perform(start, |outcome| Message::Started(outcome.map_err(Arc::new)))
}

/// Starts with the saved settings or with new ones, which are only saved once
/// they prove to work.
async fn start(new_settings: Option<Settings>) -> Result<Started, EngineError> {
    let location = Location::of_current_user()?;
    let settings = match &new_settings {
        Some(settings) => settings.clone(),
        None => Settings::load(&location.settings_file)?,
    };
    let engine = Engine::start(EngineConfig {
        settings: settings.clone(),
        queue_file: Some(QueueFile::lock(location.queue_file)?),
    })
    .await?;
    if new_settings.is_some() {
        settings.save(&location.settings_file)?;
    }
    Ok(Started {
        engine: Arc::new(engine),
        settings,
    })
}

fn exit_after(engine: Option<Arc<Engine>>) -> Task<Message> {
    match engine {
        Some(engine) => Task::future(stop(engine)).then(|()| iced::exit()),
        None => iced::exit(),
    }
}

async fn stop(engine: Arc<Engine>) {
    engine.shutdown().await;
}
