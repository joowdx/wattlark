//! The TLS front for the attendant app (010 research R2): terminates TLS on the shop LAN and
//! forwards each request to the app's own plain listener on loopback, so phones never send a
//! password or token in clear while the single binary keeps serving the owner's browser as before.

use std::future::Future;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use http_body_util::combinators::BoxBody;
use http_body_util::{BodyExt, Empty};
use hyper::body::{Bytes, Incoming};
use hyper::header::{self, HeaderName, HeaderValue};
use hyper::service::service_fn;
use hyper::{Request, Response, StatusCode, Uri};
use hyper_util::client::legacy::Client;
use hyper_util::client::legacy::connect::HttpConnector;
use hyper_util::rt::{TokioExecutor, TokioIo};
use tokio::net::TcpListener;
use tokio::sync::watch;
use tokio::task::JoinSet;
use tokio_rustls::TlsAcceptor;
use tokio_rustls::rustls::ServerConfig;

type Body = BoxBody<Bytes, hyper::Error>;
type Upstream = Client<HttpConnector, Incoming>;

/// Open connections get this long to finish once the server stops; a live feed never finishes
/// on its own, so it is cut after the wait.
const DRAIN: Duration = Duration::from_secs(5);

const FORWARDED_FOR: HeaderName = HeaderName::from_static("x-forwarded-for");
const FORWARDED_PROTO: HeaderName = HeaderName::from_static("x-forwarded-proto");

/// Accepts TLS connections on `listener` and forwards them to `upstream` until `shutdown`
/// resolves, then drains open connections for at most [`DRAIN`].
pub async fn serve(
    listener: TcpListener,
    tls: Arc<ServerConfig>,
    upstream: SocketAddr,
    shutdown: impl Future<Output = ()>,
) {
    let acceptor = TlsAcceptor::from(tls);
    let client: Upstream = Client::builder(TokioExecutor::new()).build_http();
    let (stop, stopping) = watch::channel(false);
    let mut connections = JoinSet::new();
    tokio::pin!(shutdown);

    loop {
        tokio::select! {
            () = &mut shutdown => break,
            accepted = listener.accept() => {
                let Ok((tcp, peer)) = accepted else { continue };
                let acceptor = acceptor.clone();
                let client = client.clone();
                let stopping = stopping.clone();
                connections.spawn(connection(acceptor, tcp, peer, client, upstream, stopping));
            }
            Some(_) = connections.join_next(), if !connections.is_empty() => {}
        }
    }

    let _ = stop.send(true);
    let _ = tokio::time::timeout(DRAIN, async {
        while connections.join_next().await.is_some() {}
    })
    .await;
    connections.abort_all();
}

async fn connection(
    acceptor: TlsAcceptor,
    tcp: tokio::net::TcpStream,
    peer: SocketAddr,
    client: Upstream,
    upstream: SocketAddr,
    mut stopping: watch::Receiver<bool>,
) {
    // A client that never finishes the handshake must not hold a task forever.
    let Ok(Ok(tls)) = tokio::time::timeout(Duration::from_secs(10), acceptor.accept(tcp)).await
    else {
        return;
    };
    let service = service_fn(move |request| forward(request, peer, client.clone(), upstream));
    let conn =
        hyper::server::conn::http1::Builder::new().serve_connection(TokioIo::new(tls), service);
    tokio::pin!(conn);

    tokio::select! {
        _ = conn.as_mut() => {}
        _ = stopping.changed() => {
            conn.as_mut().graceful_shutdown();
            let _ = conn.await;
        }
    }
}

async fn forward(
    mut request: Request<Incoming>,
    peer: SocketAddr,
    client: Upstream,
    upstream: SocketAddr,
) -> Result<Response<Body>, hyper::Error> {
    let path = request
        .uri()
        .path_and_query()
        .map_or("/", |path| path.as_str());
    let Ok(uri) = Uri::try_from(format!("http://{upstream}{path}")) else {
        return Ok(status(StatusCode::BAD_REQUEST));
    };
    *request.uri_mut() = uri;

    // Overwritten, never appended: whatever the phone sent about itself is not trusted.
    let headers = request.headers_mut();
    headers.remove(header::CONNECTION);
    if let Ok(ip) = HeaderValue::from_str(&peer.ip().to_string()) {
        headers.insert(FORWARDED_FOR, ip);
    }
    headers.insert(FORWARDED_PROTO, HeaderValue::from_static("https"));

    match client.request(request).await {
        Ok(response) => Ok(response.map(BodyExt::boxed)),
        Err(error) => {
            tracing::warn!(%error, "tls front: upstream unreachable");
            Ok(status(StatusCode::BAD_GATEWAY))
        }
    }
}

fn status(code: StatusCode) -> Response<Body> {
    let mut response = Response::new(Empty::new().map_err(|never| match never {}).boxed());
    *response.status_mut() = code;
    response
}
