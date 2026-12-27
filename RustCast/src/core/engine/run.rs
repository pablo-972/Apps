use std::time::Duration;

use tokio::sync::mpsc;

use super::command::Command;
use super::state::State;
use crate::core::settings::Settings;
use crate::core::types::Event;


// How often the frame rate is reported.
const STATS_EVERY: Duration = Duration::from_secs(1);


// The life of the engine: start, take commands until Shutdown, clean up.
pub(super) async fn run(
    settings: Settings,
    commands: mpsc::UnboundedSender<Command>,
    mut receiver: mpsc::UnboundedReceiver<Command>,
    events: async_channel::Sender<Event>
) {
    match State::start(settings, commands, events.clone()).await {
        Ok(mut state) => {
            serve(&mut state, &mut receiver).await;
            state.shutdown().await;
        }
        Err(error) => {
            let _ = events.try_send(Event::Error(error.to_string()));
        }
    }

    let _ = events.try_send(Event::Stopped);
}


async fn serve(state: &mut State, receiver: &mut mpsc::UnboundedReceiver<Command>) {
    let mut stats = tokio::time::interval(STATS_EVERY);

    loop {
        tokio::select! {
            command = receiver.recv() => match command {
                Some(Command::Shutdown) | None => break,
                Some(command) => state.handle(command).await,
            },
            _ = stats.tick() => state.report_stats(),
        }
    }
}
