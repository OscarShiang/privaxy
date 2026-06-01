use crate::configuration::Configuration;
use crate::PrivaxyServer;
use hyper::header::{HeaderValue, CONTENT_TYPE};
use hyper::service::{make_service_fn, service_fn};
use hyper::{Body, Method, Request, Response, Server, StatusCode};
use include_dir::{include_dir, Dir};
use serde::{Deserialize, Serialize};
use std::convert::Infallible;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::broadcast;
use tokio::time;

static UI_DIR: Dir = include_dir!("$CARGO_MANIFEST_DIR/../ui/dist");

#[derive(Serialize)]
struct SseMessage<T> {
    #[serde(rename = "type")]
    msg_type: String,
    payload: T,
}

#[derive(Deserialize)]
struct BlockingRequest {
    enabled: bool,
}

#[derive(Serialize)]
struct BlockingResponse {
    enabled: bool,
}

#[derive(Deserialize)]
struct CustomFiltersRequest {
    filters: String,
}

#[derive(Serialize)]
struct CustomFiltersResponse {
    filters: String,
}

#[derive(Deserialize)]
struct ExclusionsRequest {
    exclusions: String,
}

#[derive(Serialize)]
struct ExclusionsResponse {
    exclusions: String,
}

#[derive(Deserialize)]
pub struct FilterStatusChangeRequest {
    enabled: bool,
    file_name: String,
}

pub async fn start_web_api(privaxy_server: PrivaxyServer) {
    let make_svc = make_service_fn(move |_conn| {
        let privaxy_server = privaxy_server.clone();
        async move {
            Ok::<_, Infallible>(service_fn(move |req| {
                handle_request(req, privaxy_server.clone())
            }))
        }
    });

    let addr = SocketAddr::from(([0, 0, 0, 0], 8000));
    let server = Server::bind(&addr).serve(make_svc);

    log::info!("Web UI available at http://{}", addr);

    if let Err(e) = server.await {
        log::error!("Web API server error: {}", e);
    }
}

async fn handle_request(
    req: Request<Body>,
    privaxy_server: PrivaxyServer,
) -> Result<Response<Body>, Infallible> {
    match (req.method(), req.uri().path()) {
        (&Method::GET, "/api/statistics") => handle_statistics_sse(privaxy_server),
        (&Method::GET, "/api/blocking") => handle_get_blocking(privaxy_server),
        (&Method::POST, "/api/blocking") => handle_set_blocking(req, privaxy_server).await,
        (&Method::GET, "/api/custom_filters") => handle_get_custom_filters().await,
        (&Method::POST, "/api/custom_filters") => {
            handle_set_custom_filters(req, privaxy_server).await
        }
        (&Method::GET, "/api/exclusions") => handle_get_exclusions().await,
        (&Method::POST, "/api/exclusions") => handle_set_exclusions(req, privaxy_server).await,
        (&Method::GET, "/api/filters") => handle_get_filters().await,
        (&Method::POST, "/api/filter_status") => handle_set_filter_status(req, privaxy_server).await,
        _ => handle_static_files(req.uri().path()),
    }
}

fn handle_statistics_sse(privaxy_server: PrivaxyServer) -> Result<Response<Body>, Infallible> {
    let (tx, rx) = tokio::sync::mpsc::channel(100);
    let mut broadcast_rx = privaxy_server.requests_broadcast_sender.subscribe();

    tokio::spawn(async move {
        let mut interval = time::interval(Duration::from_millis(500));
        loop {
            tokio::select! {
                _ = interval.tick() => {
                    let stats = privaxy_server.statistics.get_serialized();
                    let msg = SseMessage {
                        msg_type: "statistics".to_string(),
                        payload: stats,
                    };
                    if let Ok(json) = serde_json::to_string(&msg) {
                        let sse_data = format!("data: {}\n\n", json);
                        if tx.send(Ok::<_, hyper::Error>(hyper::body::Bytes::from(sse_data))).await.is_err() {
                            break;
                        }
                    }
                }
                event_result = broadcast_rx.recv() => {
                    match event_result {
                        Ok(event) => {
                            let msg = SseMessage {
                                msg_type: "request".to_string(),
                                payload: event,
                            };
                            if let Ok(json) = serde_json::to_string(&msg) {
                                let sse_data = format!("data: {}\n\n", json);
                                if tx.send(Ok::<_, hyper::Error>(hyper::body::Bytes::from(sse_data))).await.is_err() {
                                    break;
                                }
                            }
                        }
                        Err(broadcast::error::RecvError::Lagged(_)) => continue,
                        Err(broadcast::error::RecvError::Closed) => break,
                    }
                }
            }
        }
    });

    let body = Body::wrap_stream(tokio_stream::wrappers::ReceiverStream::new(rx));
    let mut response = Response::new(body);
    response.headers_mut().insert(
        CONTENT_TYPE,
        HeaderValue::from_static("text/event-stream"),
    );
    response.headers_mut().insert(
        hyper::header::CACHE_CONTROL,
        HeaderValue::from_static("no-cache"),
    );
    Ok(response)
}

fn handle_get_blocking(privaxy_server: PrivaxyServer) -> Result<Response<Body>, Infallible> {
    let enabled = !*privaxy_server.blocking_disabled_store.0.read().unwrap();
    let res = BlockingResponse { enabled };
    json_response(&res)
}

async fn handle_set_blocking(
    req: Request<Body>,
    privaxy_server: PrivaxyServer,
) -> Result<Response<Body>, Infallible> {
    let body_bytes = hyper::body::to_bytes(req.into_body()).await.unwrap_or_default();
    if let Ok(parsed) = serde_json::from_slice::<BlockingRequest>(&body_bytes) {
        *privaxy_server.blocking_disabled_store.0.write().unwrap() = !parsed.enabled;
        json_response(&BlockingResponse {
            enabled: parsed.enabled,
        })
    } else {
        bad_request()
    }
}

async fn handle_get_custom_filters() -> Result<Response<Body>, Infallible> {
    let client = reqwest::Client::new();
    if let Ok(configuration) = Configuration::read_from_home(client).await {
        let filters = configuration.custom_filters.join("\n");
        json_response(&CustomFiltersResponse { filters })
    } else {
        internal_error()
    }
}

async fn handle_set_custom_filters(
    req: Request<Body>,
    privaxy_server: PrivaxyServer,
) -> Result<Response<Body>, Infallible> {
    let body_bytes = hyper::body::to_bytes(req.into_body()).await.unwrap_or_default();
    if let Ok(parsed) = serde_json::from_slice::<CustomFiltersRequest>(&body_bytes) {
        let client = reqwest::Client::new();
        let _guard = privaxy_server.configuration_save_lock.lock().await;

        if let Ok(mut configuration) = Configuration::read_from_home(client).await {
            if configuration.set_custom_filters(&parsed.filters).await.is_ok() {
                let _ = privaxy_server
                    .configuration_updater_sender
                    .send(configuration.clone())
                    .await;
                return json_response(&CustomFiltersResponse {
                    filters: parsed.filters,
                });
            }
        }
        internal_error()
    } else {
        bad_request()
    }
}

async fn handle_get_exclusions() -> Result<Response<Body>, Infallible> {
    let client = reqwest::Client::new();
    if let Ok(configuration) = Configuration::read_from_home(client).await {
        let exclusions = Vec::from_iter(configuration.exclusions.into_iter()).join("\n");
        json_response(&ExclusionsResponse { exclusions })
    } else {
        internal_error()
    }
}

async fn handle_set_exclusions(
    req: Request<Body>,
    privaxy_server: PrivaxyServer,
) -> Result<Response<Body>, Infallible> {
    let body_bytes = hyper::body::to_bytes(req.into_body()).await.unwrap_or_default();
    if let Ok(parsed) = serde_json::from_slice::<ExclusionsRequest>(&body_bytes) {
        let client = reqwest::Client::new();
        let _guard = privaxy_server.configuration_save_lock.lock().await;

        if let Ok(mut configuration) = Configuration::read_from_home(client).await {
            if configuration
                .set_exclusions(&parsed.exclusions, privaxy_server.local_exclusion_store.clone())
                .await
                .is_ok()
            {
                let _ = privaxy_server
                    .configuration_updater_sender
                    .send(configuration.clone())
                    .await;
                return json_response(&ExclusionsResponse {
                    exclusions: parsed.exclusions,
                });
            }
        }
        internal_error()
    } else {
        bad_request()
    }
}

async fn handle_get_filters() -> Result<Response<Body>, Infallible> {
    let client = reqwest::Client::new();
    if let Ok(configuration) = Configuration::read_from_home(client).await {
        #[derive(Serialize)]
        struct FiltersResponse {
            filters: Vec<crate::configuration::Filter>,
        }
        json_response(&FiltersResponse {
            filters: configuration.filters,
        })
    } else {
        internal_error()
    }
}

async fn handle_set_filter_status(
    req: Request<Body>,
    privaxy_server: PrivaxyServer,
) -> Result<Response<Body>, Infallible> {
    let body_bytes = hyper::body::to_bytes(req.into_body()).await.unwrap_or_default();
    if let Ok(requests) = serde_json::from_slice::<Vec<FilterStatusChangeRequest>>(&body_bytes) {
        let client = reqwest::Client::new();
        let _guard = privaxy_server.configuration_save_lock.lock().await;

        if let Ok(mut configuration) = Configuration::read_from_home(client).await {
            for req in requests {
                if configuration
                    .set_filter_enabled_status(&req.file_name, req.enabled)
                    .await
                    .is_err()
                {
                    return internal_error();
                }
            }
            let _ = privaxy_server
                .configuration_updater_sender
                .send(configuration.clone())
                .await;

            return json_response(&configuration.filters);
        }
        internal_error()
    } else {
        bad_request()
    }
}

fn handle_static_files(path: &str) -> Result<Response<Body>, Infallible> {
    let path = if path == "/" || path == "" {
        "index.html"
    } else {
        path.trim_start_matches('/')
    };

    let file = UI_DIR.get_file(path).or_else(|| UI_DIR.get_file("index.html"));

    match file {
        Some(file) => {
            let mime_type = mime_guess::from_path(path).first_or_octet_stream();
            let mut response = Response::new(Body::from(file.contents()));
            response.headers_mut().insert(
                CONTENT_TYPE,
                HeaderValue::from_str(mime_type.as_ref()).unwrap(),
            );
            Ok(response)
        }
        None => {
            let mut response = Response::new(Body::from("Not Found"));
            *response.status_mut() = StatusCode::NOT_FOUND;
            Ok(response)
        }
    }
}

fn json_response<T: Serialize>(data: &T) -> Result<Response<Body>, Infallible> {
    let json = serde_json::to_string(data).unwrap();
    let mut response = Response::new(Body::from(json));
    response.headers_mut().insert(
        CONTENT_TYPE,
        HeaderValue::from_static("application/json"),
    );
    Ok(response)
}

fn bad_request() -> Result<Response<Body>, Infallible> {
    let mut response = Response::new(Body::from("Bad Request"));
    *response.status_mut() = StatusCode::BAD_REQUEST;
    Ok(response)
}

fn internal_error() -> Result<Response<Body>, Infallible> {
    let mut response = Response::new(Body::from("Internal Server Error"));
    *response.status_mut() = StatusCode::INTERNAL_SERVER_ERROR;
    Ok(response)
}
