use actix_web::{web, HttpRequest, HttpResponse};
use actix_ws::Message;
use futures_util::StreamExt as _;
use serde_json::json;
use tokio::{select, sync::mpsc};

use crate::server::Handlers;

#[tracing::instrument(name = "gateways.api.routes.connect", skip(body, handlers))]
pub async fn ws(
    req: HttpRequest,
    body: web::Payload,
    handlers: web::Data<Handlers>,
) -> actix_web::Result<HttpResponse> {
    let (response, mut session, mut msg_stream) = actix_ws::handle(&req, body)?;

    actix_web::rt::spawn(async move {
        let (tx, mut rx) = mpsc::unbounded_channel::<String>();
        let r = handlers.connect_command_handler.handle(
            application::handlers::connect::ConnectCommand {
                user_id: "user".to_string(),
                user_tx: tx,
            },
        );
        if let Err(e) = r {
            log::error!("could not add session: {e}");
            return;
        }

        loop {
            select! {
                Some(Ok(msg)) = msg_stream.next() => {
                    match msg {
                        Message::Ping(bytes) => {
                            if session.pong(&bytes).await.is_err() {
                                break;
                            }
                        }
                        Message::Text(msg) => {
                            if let Err(e) = session.text(format!("got it! you sent \"{msg}\"")).await {
                                log::error!("errror: {e}");
                            }


                        }
                        _ => break,
                    }
                },
                Some(msg) = rx.recv() => {
                    if let Err(e) = session.text(msg).await {
                        log::error!("error: {e}");
                    };
                }
            };
        }

        let _ = session.close(None).await;
    });

    Ok(response)
}
