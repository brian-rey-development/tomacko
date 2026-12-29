//! The window while the engine runs.

use std::{mem, path::PathBuf, sync::Arc};

use iced::{Task, futures::stream, widget::operation, window};
use inkferry_core::{BookId, Format, Status};
use inkferry_engine::{Engine, Rejected, Snapshot};
use inkferry_storage::Settings;
use rfd::{AsyncFileDialog, FileHandle};

use crate::{app::Started, ui::SettingsForm};

pub(crate) struct Desk {
    engine: Arc<Engine>,
    settings: Settings,
    /// Files waiting for the previous ones, so books keep the order in which
    /// they were dropped.
    incoming: Vec<PathBuf>,
    pub(crate) is_adding: bool,
    pub(crate) snapshot: Snapshot,
    /// Present while the settings are open.
    pub(crate) form: Option<SettingsForm>,
    /// What could not be added, by attempt.
    pub(crate) rejected: Vec<Arc<Vec<Rejected>>>,
    pub(crate) is_drop_target: bool,
}

#[derive(Debug, Clone)]
pub(crate) enum DeskMessage {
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
    Eject,
    OpenSettings,
    EditSettings(SettingsForm),
    CloseSettings,
}

impl DeskMessage {
    pub(crate) fn from_window(event: window::Event) -> Option<Self> {
        match event {
            window::Event::FileHovered(_) => Some(Self::DragEntered),
            window::Event::FilesHoveredLeft => Some(Self::DragLeft),
            window::Event::FileDropped(path) => Some(Self::Add(vec![path])),
            _ => None,
        }
    }
}

impl Desk {
    /// Returns the desk and the task that keeps it up to date.
    pub(crate) fn new(Started { engine, settings }: Started) -> (Self, Task<DeskMessage>) {
        let changes = follow(&engine);
        let desk = Self {
            snapshot: engine.snapshot(),
            engine,
            settings,
            incoming: Vec::new(),
            is_adding: false,
            form: None,
            rejected: Vec::new(),
            is_drop_target: false,
        };
        (desk, changes)
    }

    /// Whether restarting now would cut something short.
    pub(crate) fn is_busy(&self) -> bool {
        let mut items = self.snapshot.queue.items().iter();
        self.is_adding || items.any(|item| matches!(item.status, Status::Sending { .. }))
    }

    pub(crate) fn into_engine(self) -> Arc<Engine> {
        self.engine
    }

    pub(crate) fn update(&mut self, message: DeskMessage) -> Task<DeskMessage> {
        match message {
            DeskMessage::EngineChanged => self.snapshot = self.engine.snapshot(),
            DeskMessage::PickFiles => return pick_files(),
            DeskMessage::PickFolder => return pick_folder(),
            DeskMessage::DragEntered => self.is_drop_target = true,
            DeskMessage::DragLeft => self.is_drop_target = false,
            DeskMessage::Add(paths) => {
                self.is_drop_target = false;
                self.incoming.extend(paths);
                return self.add_incoming();
            }
            DeskMessage::Added(rejected) => {
                self.is_adding = false;
                if !rejected.is_empty() {
                    self.rejected.push(rejected);
                }
                return self.add_incoming();
            }
            DeskMessage::DismissRejected => self.rejected.clear(),
            DeskMessage::Retry(id) => self.engine.retry(id),
            DeskMessage::Remove(id) => self.engine.remove(id),
            DeskMessage::RemoveSent => self.engine.remove_sent(),
            DeskMessage::Eject => self.engine.eject(),
            DeskMessage::OpenSettings => {
                self.form = Some(SettingsForm::new(&self.settings));
                return operation::focus(SettingsForm::FIRST_FIELD);
            }
            DeskMessage::EditSettings(form) => self.form = Some(form),
            DeskMessage::CloseSettings => self.form = None,
        }
        Task::none()
    }

    fn add_incoming(&mut self) -> Task<DeskMessage> {
        if self.is_adding || self.incoming.is_empty() {
            return Task::none();
        }
        self.is_adding = true;
        let engine = Arc::clone(&self.engine);
        let paths = mem::take(&mut self.incoming);
        Task::future(async move { DeskMessage::Added(Arc::new(engine.add(paths).await)) })
    }
}

/// Announces every change until the engine stops. Changes that pile up while
/// the window is busy are announced once.
fn follow(engine: &Engine) -> Task<DeskMessage> {
    Task::stream(stream::unfold(engine.subscribe(), |mut changes| async {
        changes.changed().await.ok()?;
        Some((DeskMessage::EngineChanged, changes))
    }))
}

fn pick_files() -> Task<DeskMessage> {
    let extensions: Vec<_> = Format::ALL
        .iter()
        .map(|format| format.extension())
        .collect();
    let dialog = AsyncFileDialog::new().add_filter("KOReader", &extensions);
    Task::future(dialog.pick_files()).and_then(|files| Task::done(add_picked(&files)))
}

fn pick_folder() -> Task<DeskMessage> {
    let dialog = AsyncFileDialog::new();
    Task::future(dialog.pick_folder()).and_then(|folder| Task::done(add_picked(&[folder])))
}

fn add_picked(picked: &[FileHandle]) -> DeskMessage {
    DeskMessage::Add(picked.iter().map(|file| file.path().to_owned()).collect())
}
