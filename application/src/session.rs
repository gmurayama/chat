use std::net::Ipv4Addr;

use tokio::sync::mpsc::UnboundedSender;

pub trait Session: Send + Sync {
    fn connect(&self, session: ClientSession) -> eyre::Result<()>;
    fn disconnect(&self);
}

pub struct ClientSession {
    pub user_id: String,
    pub ip: Ipv4Addr,
    pub tx: UnboundedSender<String>,
}
