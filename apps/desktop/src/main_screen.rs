//! The state of the main screen and what its buttons do.

use std::{mem, path::PathBuf, sync::Arc};

use iced::{Task, futures::stream, widget::operation, window};
use rfd::{AsyncFileDialog, FileHandle};
use tomacko_core::{BookId, Format};
use tomacko_engine::{Engine, Rejected, Snapshot};
use tomacko_storage::Settings;

use crate::{finder, startup::Started, ui::SettingsForm};

pub(crate) struct MainScreen {
    engine: Arc<Engine>,
    settings: Settings,
    /// Files waiting for the previous ones, so books keep the order in which
    /// they were dropped.
    incoming: Vec<PathBuf>,
    pub(crate) is_adding: bool,
    pub(crate) snapshot: Snapshot,
    /// Present while the settings are open.
    pub(crate) form: Option<SettingsForm>,
    /// The files that could not be added, by attempt.
    pub(crate) rejected: Vec<Arc<Vec<Rejected>>>,
    pub(crate) is_drop_target: bool,
    pub(crate) is_completed_collapsed: bool,
}

#[derive(Debug, Clone)]
pub(crate) enum MainMessage {
    EngineChanged,
    PickFiles,
    PickFolder,
    DragEntered,
    DragLeft,
    Add(Vec<PathBuf>),
    Added(Arc<Vec<Rejected>>),
    DismissRejected,
    Retry(BookId),
    Remove(BookId),
    RemoveSent,
    ToggleCompleted,
    Eject,
    OpenSettings,
    EditSettings(SettingsForm),
    CloseSettings,
}

impl MainMessage {
    pub(crate) fn from_window(event: window::Event) -> Option<Self> {
        match event {
            window::Event::FileHovered(_) => Some(Self::DragEntered),
            window::Event::FilesHoveredLeft => Some(Self::DragLeft),
            window::Event::FileDropped(path) => Some(Self::Add(vec![path])),
            _ => None,
        }
    }
}

impl MainScreen {
    /// Returns the screen and the task that keeps it up to date.
    pub(crate) fn new(Started { engine, settings }: Started) -> (Self, Task<MainMessage>) {
        let changes = follow(&engine);
        let screen = Self {
            snapshot: engine.snapshot(),
            engine,
            settings,
            incoming: Vec::new(),
            is_adding: false,
            form: None,
            rejected: Vec::new(),
            is_drop_target: false,
            is_completed_collapsed: false,
        };
        (screen, changes)
    }

    /// Whether restarting now would interrupt something.
    pub(crate) fn is_busy(&self) -> bool {
        self.is_adding || self.is_sending()
    }

    pub(crate) fn is_sending(&self) -> bool {
        let mut items = self.snapshot.queue.items().iter();
        items.any(|item| item.status.is_sending())
    }

    pub(crate) fn is_using(&self, settings: &Settings) -> bool {
        self.settings == *settings
    }

    /// Returns whether it worked. Otherwise the form shows the reason.
    pub(crate) fn save_finder_action(&mut self, is_wanted: bool) -> bool {
        if is_wanted == finder::is_installed() {
            return true;
        }
        let outcome = if is_wanted {
            finder::install()
        } else {
            finder::remove()
        };
        if let (Err(error), Some(form)) = (&outcome, &mut self.form) {
            form.finder_error = Some(error.to_string());
        }
        outcome.is_ok()
    }

    pub(crate) fn into_engine(self) -> Arc<Engine> {
        self.engine
    }

    pub(crate) fn update(&mut self, message: MainMessage) -> Task<MainMessage> {
        match message {
            MainMessage::EngineChanged => self.snapshot = self.engine.snapshot(),
            MainMessage::PickFiles => return pick_files(),
            MainMessage::PickFolder => return pick_folder(),
            MainMessage::DragEntered => self.is_drop_target = true,
            MainMessage::DragLeft => self.is_drop_target = false,
            MainMessage::Add(paths) => {
                self.is_drop_target = false;
                self.incoming.extend(paths);
                return self.add_incoming();
            }
            MainMessage::Added(rejected) => {
                self.is_adding = false;
                if !rejected.is_empty() {
                    self.rejected.push(rejected);
                }
                return self.add_incoming();
            }
            MainMessage::DismissRejected => self.rejected.clear(),
            MainMessage::Retry(id) => self.engine.retry(id),
            MainMessage::Remove(id) => self.engine.remove(id),
            MainMessage::RemoveSent => self.engine.remove_sent(),
            MainMessage::ToggleCompleted => {
                self.is_completed_collapsed = !self.is_completed_collapsed;
            }
            MainMessage::Eject => self.engine.eject(),
            MainMessage::OpenSettings => {
                self.form = Some(SettingsForm::new(&self.settings));
                return operation::focus(SettingsForm::FIRST_FIELD);
            }
            MainMessage::EditSettings(form) => self.form = Some(form),
            MainMessage::CloseSettings => self.form = None,
        }
        Task::none()
    }

    fn add_incoming(&mut self) -> Task<MainMessage> {
        if self.is_adding || self.incoming.is_empty() {
            return Task::none();
        }
        self.is_adding = true;
        let engine = Arc::clone(&self.engine);
        let paths = mem::take(&mut self.incoming);
        Task::future(async move { MainMessage::Added(Arc::new(engine.add(paths).await)) })
    }
}

/// Announces every change until the engine stops. Changes that pile up while
/// the window is busy are announced once.
fn follow(engine: &Engine) -> Task<MainMessage> {
    Task::stream(stream::unfold(engine.subscribe(), |mut changes| async {
        changes.changed().await.ok()?;
        Some((MainMessage::EngineChanged, changes))
    }))
}

fn pick_files() -> Task<MainMessage> {
    let extensions: Vec<_> = Format::ALL
        .iter()
        .map(|format| format.extension())
        .collect();
    let dialog = AsyncFileDialog::new().add_filter("KOReader", &extensions);
    Task::future(dialog.pick_files()).and_then(|files| Task::done(add_picked(&files)))
}

fn pick_folder() -> Task<MainMessage> {
    let dialog = AsyncFileDialog::new();
    Task::future(dialog.pick_folder()).and_then(|folder| Task::done(add_picked(&[folder])))
}

fn add_picked(picked: &[FileHandle]) -> MainMessage {
    MainMessage::Add(picked.iter().map(|file| file.path().to_owned()).collect())
}
