//! Starts, restarts and stops the engine, and tells which screen to show.

use std::{mem, path::PathBuf, sync::Arc};

use iced::{
    Element, Event, Subscription, Task, Theme, event,
    keyboard::{self, Key, key},
    system, task, theme,
    widget::operation,
    window,
};
use tomacko_engine::{Engine, EngineConfig, EngineError};
use tomacko_storage::{Location, QueueFile, Settings, StorageError};

use crate::{
    finder, handoff,
    main_screen::{MainMessage, MainScreen},
    texts::Texts,
    ui,
};

pub(crate) struct App {
    texts: &'static Texts,
    theme: Theme,
    stage: Stage,
    /// Present while other instances can hand files over.
    receiver: Option<task::Handle>,
}

pub(crate) enum Stage {
    /// Holds the files that arrive before the engine is ready.
    Starting(Vec<PathBuf>),
    Running(Box<MainScreen>),
    Closing {
        is_sending: bool,
    },
    /// Keeps the files for the next attempt.
    Failed(Arc<EngineError>, Vec<PathBuf>),
}

#[derive(Debug, Clone)]
pub(crate) enum Message {
    Start,
    Started(Result<Started, Arc<EngineError>>),
    /// Another instance was open and took the files.
    HandedOver,
    Main(MainMessage),
    /// Another instance hands over its files.
    Received(Vec<PathBuf>),
    SaveSettings {
        settings: Settings,
        is_in_finder: bool,
    },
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
    pub(crate) fn new(files: Vec<PathBuf>) -> (Self, Task<Message>) {
        if finder::IS_AVAILABLE && finder::is_installed() {
            // The app may be in another folder since the last time.
            let _ = finder::install();
        }
        let app = Self {
            texts: Texts::of_system(),
            theme: ui::theme(theme::Mode::None),
            stage: Stage::Starting(files.clone()),
            receiver: None,
        };
        let detect_theme = system::theme().map(Message::SystemThemeChanged);
        (app, Task::batch([start_or_hand_over(files), detect_theme]))
    }

    pub(crate) fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            // Only the screen of a failed start can ask for this.
            Message::Start => {
                let files = match &mut self.stage {
                    Stage::Failed(_, files) => mem::take(files),
                    _ => return Task::none(),
                };
                self.stage = Stage::Starting(files.clone());
                start_or_hand_over(files)
            }
            Message::Started(outcome) => self.finish_starting(outcome),
            Message::HandedOver => iced::exit(),
            Message::Main(message) => self.update_screen(message),
            Message::Received(files) => {
                Task::batch([self.update_screen(MainMessage::Add(files)), show_window()])
            }
            Message::SaveSettings {
                settings,
                is_in_finder,
            } => self.save(settings, is_in_finder),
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
                Event::Window(event) => MainMessage::from_window(event).map(Message::Main),
                Event::Keyboard(keyboard::Event::KeyPressed {
                    key: Key::Named(key),
                    modifiers,
                    ..
                }) => match key {
                    key::Named::Escape => Some(Message::Main(MainMessage::CloseSettings)),
                    key::Named::Enter => Some(Message::Start),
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
                let (mut screen, changes) = MainScreen::new(started);
                let adding = screen.update(MainMessage::Add(early_files));
                self.stage = Stage::Running(Box::new(screen));
                Task::batch([
                    Task::batch([changes, adding]).map(Message::Main),
                    self.receive_files(),
                ])
            }
            Err(error) => {
                self.receiver = None;
                self.stage = Stage::Failed(error, early_files);
                Task::none()
            }
        }
    }

    fn update_screen(&mut self, message: MainMessage) -> Task<Message> {
        match (&mut self.stage, message) {
            (Stage::Running(screen), message) => return screen.update(message).map(Message::Main),
            (Stage::Starting(files) | Stage::Failed(_, files), MainMessage::Add(paths)) => {
                files.extend(paths);
            }
            _ => {}
        }
        Task::none()
    }

    fn receive_files(&mut self) -> Task<Message> {
        if self.receiver.is_some() {
            return Task::none();
        }
        let (files, receiver) = Task::run(handoff::receive(), Message::Received).abortable();
        self.receiver = Some(receiver.abort_on_drop());
        files
    }

    fn save(&mut self, settings: Settings, is_in_finder: bool) -> Task<Message> {
        let Stage::Running(screen) = &mut self.stage else {
            return Task::none();
        };
        if !screen.save_finder_action(is_in_finder) {
            return Task::none();
        }
        if screen.is_using(&settings) {
            return self.update_screen(MainMessage::CloseSettings);
        }
        // Files may have arrived after the button was shown.
        if screen.is_busy() {
            return Task::none();
        }
        self.restart(settings)
    }

    fn restart(&mut self, settings: Settings) -> Task<Message> {
        match mem::replace(&mut self.stage, Stage::Starting(Vec::new())) {
            Stage::Running(screen) => {
                let engine = screen.into_engine();
                Task::future(async move {
                    stop(engine).await;
                    Message::Started(start(Some(settings)).await.map_err(Arc::new))
                })
            }
            stage => {
                self.stage = stage;
                Task::none()
            }
        }
    }

    fn close(&mut self) -> Task<Message> {
        self.receiver = None;
        let is_sending = matches!(&self.stage, Stage::Running(screen) if screen.is_sending());
        match mem::replace(&mut self.stage, Stage::Closing { is_sending }) {
            Stage::Running(screen) => exit_after(Some(screen.into_engine())),
            // It exits as soon as it finishes starting.
            Stage::Starting(_) => Task::none(),
            // A second request exits without waiting.
            Stage::Closing { .. } | Stage::Failed(..) => iced::exit(),
        }
    }
}

/// Of two instances that open at the same time, the one that does not get the
/// queue hands its files over once the other is ready.
fn start_or_hand_over(files: Vec<PathBuf>) -> Task<Message> {
    Task::future(async move {
        let outcome = start(None).await;
        let is_in_use = matches!(outcome, Err(EngineError::Storage(StorageError::InUse)));
        if is_in_use && handoff::send_when_ready(&files).await.is_ok() {
            Message::HandedOver
        } else {
            Message::Started(outcome.map_err(Arc::new))
        }
    })
}

/// Starts with the saved settings or with new ones, which are only saved if the
/// engine starts.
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

fn show_window() -> Task<Message> {
    window::latest().and_then(|window| {
        Task::batch([window::minimize(window, false), window::gain_focus(window)])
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
