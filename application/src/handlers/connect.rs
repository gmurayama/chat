use tokio::sync::mpsc::UnboundedSender;

use crate::session::{ClientSession, Session};

pub struct ConnectCommandHandler {
    sessions: Box<dyn Session>,
}

pub struct ConnectCommand {
    pub user_id: String,
    pub user_tx: UnboundedSender<String>,
}

impl ConnectCommandHandler {
    pub fn new(sessions: Box<dyn Session>) -> Self {
        ConnectCommandHandler { sessions }
    }

    pub fn handle(&self, cmd: ConnectCommand) -> Result<String, String> {
        self.sessions
            .connect(ClientSession {
                user_id: cmd.user_id,
                ip: todo!(),
                tx: cmd.user_tx,
            })
            .map_err(|e| e.to_string())?;
        todo!();
    }
}
