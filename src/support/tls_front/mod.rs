//! The TLS front for the attendant app (010 research R2): terminates TLS on the shop LAN and
//! forwards each request to the app's own plain listener on loopback, so phones never send a
//! password or token in clear while the single binary keeps serving the owner's browser as before.

mod certificate;

use std::future::Future;
use std::io;
use std::net::SocketAddr;
use std::path::Path;
use std::sync::{Arc, Mutex};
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
use tokio::sync::{oneshot, watch};
use tokio::task::{JoinHandle, JoinSet};
use tokio_rustls::TlsAcceptor;
use tokio_rustls::rustls::ServerConfig;

pub use certificate::Identity;

type Body = BoxBody<Bytes, hyper::Error>;
type Upstream = Client<HttpConnector, Incoming>;

/// Open connections get this long to finish once the server stops; a live feed never finishes
/// on its own, so it is cut after the wait.
const DRAIN: Duration = Duration::from_secs(5);

const FORWARDED_FOR: HeaderName = HeaderName::from_static("x-forwarded-for");
const FORWARDED_PROTO: HeaderName = HeaderName::from_static("x-forwarded-proto");

/// Where the shop's certificate and key live.
pub fn identity_dir() -> std::path::PathBuf {
    let config = laravel::config::config();
    let wattlark = config.section::<crate::config::Wattlark>();
    std::path::Path::new(&wattlark.data_dir).join("tls")
}

/// The front as the server runs it: started once, stopped at shutdown.
#[derive(Default)]
pub struct TlsFront {
    running: Mutex<Option<Running>>,
}

struct Running {
    fingerprint: String,
    addr: SocketAddr,
    stop: oneshot::Sender<()>,
    served: JoinHandle<()>,
}

impl TlsFront {
    /// Loads or makes the certificate in `dir`, listens on `bind` and forwards to `upstream`.
    /// Does nothing once running.
    pub async fn start(
        &self,
        dir: &Path,
        bind: SocketAddr,
        upstream: SocketAddr,
    ) -> io::Result<()> {
        if self.is_running() {
            return Ok(());
        }
        let identity = Identity::load_or_create(dir)?;
        let tls = identity.server_config()?;
        let listener = TcpListener::bind(bind).await?;
        let addr = listener.local_addr()?;
        let (stop, stopped) = oneshot::channel();
        let served = tokio::spawn(serve(listener, tls, upstream, async {
            let _ = stopped.await;
        }));
        tracing::info!(%addr, fingerprint = identity.fingerprint(), "tls front listening");
        let mut running = self.running.lock().unwrap();
        if running.is_some() {
            served.abort();
            return Ok(());
        }
        *running = Some(Running {
            fingerprint: identity.fingerprint().to_owned(),
            addr,
            stop,
            served,
        });
        Ok(())
    }

    pub fn is_running(&self) -> bool {
        self.running.lock().unwrap().is_some()
    }

    pub fn addr(&self) -> Option<SocketAddr> {
        self.running.lock().unwrap().as_ref().map(|r| r.addr)
    }

    pub fn fingerprint(&self) -> Option<String> {
        self.running
            .lock()
            .unwrap()
            .as_ref()
            .map(|r| r.fingerprint.clone())
    }

    /// Stops accepting and waits for open connections to drain (at most [`DRAIN`]).
    pub async fn stop(&self) {
        let Some(running) = self.running.lock().unwrap().take() else {
            return;
        };
        let _ = running.stop.send(());
        let _ = running.served.await;
    }
}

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
