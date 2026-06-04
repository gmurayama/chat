use application::session::{ClientSession, Session};
use dashmap::DashMap;

pub struct RedisSession {
    cli: redis::Client,
    sessions: DashMap<String, ClientSession>,
}

impl RedisSession {
    pub fn new(conn_string: String) -> eyre::Result<Self> {
        let client = redis::Client::open(conn_string)?;
        Ok(RedisSession {
            cli: client,
            sessions: DashMap::new(),
        })
    }
}

impl Session for RedisSession {
    fn connect(&self, session: ClientSession) -> eyre::Result<()> {
        let user_id = session.user_id.clone();
        self.sessions.insert(user_id.clone(), session);

        let result = {
            let conn = self.cli.get_connection()?;
            Ok(())
        };

        if result.is_err() {
            self.sessions.remove(&user_id);
        }

        result
    }

    fn disconnect(&self) {
        todo!()
    }
}
