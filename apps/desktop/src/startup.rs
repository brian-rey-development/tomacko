//! Starts and stops the engine.

use std::{path::PathBuf, sync::Arc};

use iced::Task;
use tomacko_engine::{Engine, EngineConfig, EngineError};
use tomacko_storage::{Location, QueueFile, Settings, StorageError};

use crate::{app::Message, handoff};

#[derive(Debug, Clone)]
pub(crate) struct Started {
    pub(crate) engine: Arc<Engine>,
    pub(crate) settings: Settings,
}

/// Of two instances that open at the same time, the one that does not get the
/// queue hands its files over once the other is ready.
pub(crate) fn start_or_hand_over(files: Vec<PathBuf>) -> Task<Message> {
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
pub(crate) async fn start(new_settings: Option<Settings>) -> Result<Started, EngineError> {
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

pub(crate) async fn stop(engine: Arc<Engine>) {
    engine.shutdown().await;
}
