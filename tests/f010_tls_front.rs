//! The TLS front (010 research R2): forwards over loopback with the real peer, streams, and stops.

use std::convert::Infallible;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::{Duration, Instant};

use app::support::tls_front;
use http_body_util::{BodyExt, Empty, StreamBody};
use hyper::body::{Bytes, Frame, Incoming};
use hyper::service::service_fn;
use hyper::{Request, Response};
use hyper_util::rt::TokioIo;
use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::crypto::{CryptoProvider, ring, verify_tls12_signature, verify_tls13_signature};
use rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer, ServerName, UnixTime};
use rustls::{ClientConfig, DigitallySignedStruct, Error, ServerConfig, SignatureScheme};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::oneshot;
use tokio_rustls::TlsConnector;

#[tokio::test]
async fn forwards_with_the_real_peer_and_https() {
    let front = Front::start().await;
    let response = front
        .get("/echo", Some("10.9.9.9"))
        .await
        .collect()
        .await
        .unwrap()
        .to_bytes();
    assert_eq!(&response[..], b"for=127.0.0.1 proto=https path=/echo?x=1");
}

#[tokio::test]
async fn streams_before_the_body_ends() {
    let front = Front::start().await;
    let started = Instant::now();
    let mut body = front.get("/stream", None).await;
    let first = body.frame().await.unwrap().unwrap().into_data().unwrap();
    assert_eq!(&first[..], b"first");
    assert!(
        started.elapsed() < Duration::from_millis(400),
        "first chunk was held back"
    );
}

#[tokio::test]
async fn stops_even_with_a_live_feed_open() {
    let front = Front::start().await;
    let mut body = front.get("/stream", None).await;
    body.frame().await.unwrap().unwrap();
    let started = Instant::now();
    front.stop.send(()).unwrap();
    tokio::time::timeout(Duration::from_secs(7), front.served)
        .await
        .expect("front did not stop")
        .unwrap();
    assert!(
        started.elapsed() >= Duration::from_secs(4),
        "open feed was not given time"
    );
}

struct Front {
    addr: SocketAddr,
    stop: oneshot::Sender<()>,
    served: tokio::task::JoinHandle<()>,
}

impl Front {
    async fn start() -> Self {
        let upstream = upstream().await;
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let (stop, stopped) = oneshot::channel();
        let served = tokio::spawn(tls_front::serve(
            listener,
            server_config(),
            upstream,
            async {
                let _ = stopped.await;
            },
        ));
        Self { addr, stop, served }
    }

    async fn get(&self, path: &str, spoofed: Option<&str>) -> Incoming {
        let tcp = TcpStream::connect(self.addr).await.unwrap();
        let name = ServerName::try_from("192.168.1.5").unwrap();
        let tls = connector().connect(name, tcp).await.unwrap();
        let (mut sender, conn) = hyper::client::conn::http1::handshake(TokioIo::new(tls))
            .await
            .unwrap();
        tokio::spawn(conn);
        let mut request = Request::get(format!("{path}?x=1")).header("host", "192.168.1.5:8721");
        if let Some(ip) = spoofed {
            request = request.header("x-forwarded-for", ip);
        }
        let response = sender.send_request(request.body(Empty::<Bytes>::new()).unwrap());
        response.await.unwrap().into_body()
    }
}

async fn upstream() -> SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        loop {
            let (tcp, _) = listener.accept().await.unwrap();
            tokio::spawn(
                hyper::server::conn::http1::Builder::new()
                    .serve_connection(TokioIo::new(tcp), service_fn(answer)),
            );
        }
    });
    addr
}

type Chunks = StreamBody<futures::stream::BoxStream<'static, Result<Frame<Bytes>, Infallible>>>;

async fn answer(request: Request<Incoming>) -> Result<Response<Chunks>, Infallible> {
    let header = |name: &str| {
        let value = request.headers().get(name);
        value.map_or("-", |v| v.to_str().unwrap()).to_owned()
    };
    let chunks: Vec<Bytes> = if request.uri().path() == "/stream" {
        vec![Bytes::from_static(b"first")]
    } else {
        let path = request.uri().path_and_query().unwrap();
        let echo = format!(
            "for={} proto={} path={path}",
            header("x-forwarded-for"),
            header("x-forwarded-proto")
        );
        vec![Bytes::from(echo)]
    };
    let endless = request.uri().path() == "/stream";
    let stream = futures::stream::unfold((chunks, endless), |(mut chunks, endless)| async move {
        if let Some(chunk) = chunks.pop() {
            return Some((Ok(Frame::data(chunk)), (chunks, endless)));
        }
        if !endless {
            return None;
        }
        tokio::time::sleep(Duration::from_secs(60)).await;
        Some((
            Ok(Frame::data(Bytes::from_static(b"late"))),
            (chunks, endless),
        ))
    });
    Ok(Response::new(StreamBody::new(Box::pin(stream) as _)))
}

fn server_config() -> Arc<ServerConfig> {
    let key = rcgen::KeyPair::generate_for(&rcgen::PKCS_ECDSA_P256_SHA256).unwrap();
    let cert = rcgen::CertificateParams::new(vec!["wattlark".into()])
        .unwrap()
        .self_signed(&key)
        .unwrap();
    let key = PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(key.serialize_der()));
    let config = ServerConfig::builder_with_provider(Arc::new(ring::default_provider()))
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_no_client_auth()
        .with_single_cert(vec![cert.der().clone()], key)
        .unwrap();
    Arc::new(config)
}

fn connector() -> TlsConnector {
    let provider = Arc::new(ring::default_provider());
    let config = ClientConfig::builder_with_provider(provider.clone())
        .with_safe_default_protocol_versions()
        .unwrap()
        .dangerous()
        .with_custom_certificate_verifier(Arc::new(AnyCertificate(provider)))
        .with_no_client_auth();
    TlsConnector::from(Arc::new(config))
}

/// The app pins the key instead (T030); here only the front's forwarding is under test.
#[derive(Debug)]
struct AnyCertificate(Arc<CryptoProvider>);

impl ServerCertVerifier for AnyCertificate {
    fn verify_server_cert(
        &self,
        _: &CertificateDer<'_>,
        _: &[CertificateDer<'_>],
        _: &ServerName<'_>,
        _: &[u8],
        _: UnixTime,
    ) -> Result<ServerCertVerified, Error> {
        Ok(ServerCertVerified::assertion())
    }

    fn verify_tls12_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, Error> {
        let algorithms = &self.0.signature_verification_algorithms;
        verify_tls12_signature(message, cert, dss, algorithms)
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, Error> {
        let algorithms = &self.0.signature_verification_algorithms;
        verify_tls13_signature(message, cert, dss, algorithms)
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.0.signature_verification_algorithms.supported_schemes()
    }
}
