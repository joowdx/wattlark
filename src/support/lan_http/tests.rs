use tokio::net::TcpListener;
use tokio::task::JoinHandle;

use super::*;

const TIME: Duration = Duration::from_secs(2);

/// A server that takes one request, answers `answer` and gives back what it was asked. With
/// `hangs` it keeps the connection open after that.
async fn once(answer: Vec<u8>, hangs: bool) -> (String, JoinHandle<String>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}/a/path", listener.local_addr().unwrap());
    let server = tokio::spawn(async move {
        let (mut stream, _) = listener.accept().await.unwrap();
        let mut asked = vec![0; 4096];
        let n = stream.read(&mut asked).await.unwrap();
        // The client may hang up on an answer that is too long.
        let _ = stream.write_all(&answer).await;
        if hangs {
            std::future::pending::<()>().await;
        }
        String::from_utf8_lossy(&asked[..n]).into_owned()
    });
    (url, server)
}

fn with_body(length: usize) -> Vec<u8> {
    let head = format!("HTTP/1.1 200 OK\r\nContent-Length: {length}\r\n\r\n");
    [head.into_bytes(), vec![b'x'; length]].concat()
}

#[tokio::test]
async fn a_get_has_no_body_and_gives_the_headers_back() {
    let answer = "HTTP/1.1 401 Unauthorized\r\nWWW-Authenticate: One\r\n\
                  www-authenticate: Two\r\nContent-Length: 2\r\n\r\nno";
    let (url, server) = once(answer.into(), false).await;
    let reply = get(&url, &[("authorization", "Digest x")], TIME)
        .await
        .unwrap();
    assert_eq!((reply.status, reply.ok()), (401, false));
    assert_eq!(reply.body, b"no");
    let asked: Vec<_> = reply.values("www-authenticate").collect();
    assert_eq!(asked, ["One", "Two"]);

    let sent = server.await.unwrap();
    assert!(sent.starts_with("GET /a/path HTTP/1.1\r\n"), "{sent}");
    assert!(sent.contains("\r\nAuthorization: Digest x\r\n"), "{sent}");
    assert!(!sent.contains("Content-Length"), "{sent}");
}

#[tokio::test]
async fn an_answer_is_read_up_to_64_kb() {
    let (url, _server) = once(with_body(60_000), false).await;
    assert_eq!(get(&url, &[], TIME).await.unwrap().body.len(), 60_000);

    let endless = [b"HTTP/1.1 200 OK\r\n\r\n".to_vec(), vec![b'x'; 70_000]].concat();
    let chunked = b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\nffffffffffffffff\r\n";
    for long in [with_body(70_000), endless, chunked.to_vec()] {
        let (url, _server) = once(long.clone(), false).await;
        assert_eq!(get(&url, &[], TIME).await.unwrap_err(), HttpError::Body);
        let (url, _server) = once(long, false).await;
        assert_eq!(post(&url, &[], b"").await.unwrap_err(), HttpError::Body);
    }
}

#[tokio::test]
async fn an_answer_that_is_cut_off_is_an_error() {
    let mut cut = with_body(100);
    cut.truncate(cut.len() - 50);
    let (url, _server) = once(cut, false).await;
    assert_eq!(get(&url, &[], TIME).await.unwrap_err(), HttpError::Body);
}

#[tokio::test]
async fn a_get_ends_in_time_and_tells_who_did_not_answer() {
    let (url, server) = once(b"HTTP/1.1 200 OK\r\n".to_vec(), true).await;
    let since = std::time::Instant::now();
    let error = get(&url, &[], Duration::from_millis(100))
        .await
        .unwrap_err();
    assert_eq!(error, HttpError::AnswerTimeout);
    assert!(since.elapsed() < Duration::from_secs(1));
    assert_eq!(error.at(&url), DriverError::Timeout);
    server.abort();
    let _ = server.await;

    let error = get(&url, &[], TIME).await.unwrap_err();
    assert_eq!(error, HttpError::Refused);
    assert!(error.never_connected());
}
