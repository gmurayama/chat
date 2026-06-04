use actix_web::middleware::ErrorHandlers;
use actix_web::{web, App, HttpResponse, HttpServer, Responder};
use application::handlers::connect::ConnectCommandHandler;
use infrastructure::session::RedisSession;
use prometheus_client::{encoding::text::encode, registry::Registry};
use serde_json::json;
use std::net::TcpListener;
use std::sync::Mutex;
use tracing::log;

use crate::middlewares::error_header::add_error_header;
use crate::middlewares::{metrics::Metrics, tracing::Tracing};
use crate::routes;

async fn healthcheck() -> impl Responder {
    HttpResponse::Ok().json(json!({}))
}

async fn metrics_handler(metrics_state: web::Data<Mutex<Registry>>) -> impl Responder {
    let registry = metrics_state.lock().unwrap();
    let mut body = String::new();
    encode(&mut body, &registry).unwrap();
    HttpResponse::Ok()
        .content_type("application/openmetrics-text; version=1.0.0; charset=utf-8")
        .body(body)
}

pub struct AppState {
    pub registry: Mutex<Registry>,
}

pub struct Handlers {
    pub connect_command_handler: ConnectCommandHandler,
}

pub struct Settings {
    pub app: AppSettings,
    pub metrics: MetricSettings,
}

pub struct AppSettings {
    pub host: String,
    pub port: u16,
    pub request_timeout_sec: u64,
}

pub struct MetricSettings {
    pub host: String,
    pub port: u16,
    pub registry: Registry,
}

pub struct Server {
    port: u16,
    server: actix_web::dev::Server,
    metrics_server: actix_web::dev::Server,
}

impl Server {
    pub fn setup(settings: Settings) -> eyre::Result<Server> {
        let listener = TcpListener::bind(format!("{}:{}", settings.app.host, settings.app.port))?;
        let metrics_listener = TcpListener::bind(format!(
            "{}:{}",
            settings.metrics.host, settings.metrics.port
        ))?;

        let port = listener.local_addr()?.port();

        let mut registry = settings.metrics.registry;
        let metrics_middleware = Metrics::new(&mut registry);

        let metrics_state = web::Data::new(Mutex::new(registry));

        let redis_conn_string = String::new();
        let redis_session = RedisSession::new(redis_conn_string)?;
        let handlers = Handlers {
            connect_command_handler: ConnectCommandHandler::new(Box::new(redis_session)),
        };
        let handlers = web::Data::new(handlers);

        let server = HttpServer::new(move || {
            App::new()
                .app_data(handlers.clone())
                .wrap(Tracing::middleware())
                .wrap(metrics_middleware.clone())
                .wrap(ErrorHandlers::new().default_handler(add_error_header))
                .service(
                    web::scope("/v1")
                        .route("/healthcheck", web::get().to(healthcheck))
                        .route("/ws", web::get().to(routes::ws)),
                )
        })
        .listen(listener)
        .inspect(|_| {
            log::info!(
                "Started listening on {}:{}",
                settings.app.host,
                settings.app.port
            );
        })?
        .run();

        let metrics_server = HttpServer::new(move || {
            App::new()
                .app_data(metrics_state.clone())
                .route("/metrics", web::get().to(metrics_handler))
        })
        .listen(metrics_listener)
        .inspect(|_| {
            log::info!(
                "Metrics Server listening on {}:{}",
                settings.metrics.host,
                settings.metrics.port
            );
        })?
        .run();

        let server = Server {
            port,
            server,
            metrics_server,
        };

        Ok(server)
    }

    pub fn port(&self) -> u16 {
        self.port
    }

    pub async fn run(self) -> Result<(), std::io::Error> {
        let result = futures_util::join!(self.metrics_server, self.server);

        match result {
            (Err(e1), Err(e2)) => Err(std::io::Error::other(format!("{}\n{}", e1, e2))),
            (Ok(_), Err(err)) | (Err(err), Ok(_)) => Err(err),
            _ => Ok(()),
        }
    }
}
