//! Fixed loopback HTTP fixture, never a production model or network transport.
use serde_json::json;
use std::{
    io::{BufRead, BufReader, Read, Write},
    net::{TcpListener, TcpStream},
    sync::{
        atomic::{AtomicBool, AtomicUsize, Ordering},
        Arc,
    },
    thread::{self, JoinHandle},
    time::Duration,
};

pub struct Model {
    pub url: String,
    stop: Arc<AtomicBool>,
    requests: Arc<AtomicUsize>,
    worker: Option<JoinHandle<()>>,
}

impl Model {
    pub fn start() -> Self {
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let url = format!("http://{}/v1", listener.local_addr().unwrap());
        listener.set_nonblocking(true).unwrap();
        let stop = Arc::new(AtomicBool::new(false));
        let requests = Arc::new(AtomicUsize::new(0));
        let signal = Arc::clone(&stop);
        let count = Arc::clone(&requests);
        let worker = thread::spawn(move || {
            while !signal.load(Ordering::Relaxed) {
                match listener.accept() {
                    Ok((stream, _)) => {
                        respond(stream);
                        assert!(
                            count.fetch_add(1, Ordering::Relaxed) < 8,
                            "model request limit"
                        );
                    }
                    Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                        thread::sleep(Duration::from_millis(10))
                    }
                    Err(error) => panic!("loopback fixture accept: {error}"),
                }
            }
        });
        Self {
            url,
            stop,
            requests,
            worker: Some(worker),
        }
    }

    pub fn finish(mut self) -> usize {
        self.stop.store(true, Ordering::Relaxed);
        self.worker
            .take()
            .unwrap()
            .join()
            .expect("model fixture worker");
        self.requests.load(Ordering::Relaxed)
    }
}

impl Drop for Model {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

fn respond(mut stream: TcpStream) {
    // Windows accepted sockets inherit the listener's nonblocking setting.
    // This worker uses bounded blocking I/O, so set its mode explicitly.
    stream.set_nonblocking(false).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(3)))
        .unwrap();
    stream
        .set_write_timeout(Some(Duration::from_secs(3)))
        .unwrap();
    let mut reader = BufReader::new(&mut stream);
    let mut headers = Vec::new();
    loop {
        let mut line = Vec::new();
        let limit = 32768usize.checked_sub(headers.len()).expect("header limit");
        let count = reader
            .by_ref()
            .take(limit as u64 + 1)
            .read_until(b'\n', &mut line)
            .unwrap();
        assert!(count > 0 && count <= limit, "bounded HTTP header");
        headers.extend_from_slice(&line);
        if line == b"\r\n" {
            break;
        }
    }
    let headers = std::str::from_utf8(&headers).unwrap();
    assert!(
        headers.starts_with("POST /v1/responses HTTP/1.1\r\n"),
        "unexpected fixture route: {}",
        headers
            .lines()
            .next()
            .unwrap_or("")
            .chars()
            .take(160)
            .collect::<String>()
    );
    assert!(
        !headers.to_ascii_lowercase().contains("transfer-encoding:"),
        "chunked fixture request unsupported"
    );
    let lengths: Vec<usize> = headers
        .lines()
        .filter_map(|line| {
            let (key, value) = line.split_once(':')?;
            key.eq_ignore_ascii_case("content-length")
                .then(|| value.trim().parse().unwrap())
        })
        .collect();
    assert_eq!(lengths.len(), 1);
    assert!(lengths[0] <= 1024 * 1024, "bounded model request");
    // Consume without logging, parsing or retaining prompt/tool contents.
    let copied = std::io::copy(&mut reader.take(lengths[0] as u64), &mut std::io::sink()).unwrap();
    assert_eq!(copied, lengths[0] as u64);
    let events = [
        json!({"type":"response.created","response":{"id":"fixture_response"}}),
        json!({"type":"response.output_item.done","item":{"type":"message","role":"assistant","id":"fixture_message","content":[{"type":"output_text","text":"Compatibility fixture."}]}}),
        json!({"type":"response.completed","response":{"id":"fixture_response","usage":{"input_tokens":0,"input_tokens_details":null,"output_tokens":0,"output_tokens_details":null,"total_tokens":0}}}),
    ];
    let body: String = events
        .iter()
        .map(|event| {
            format!(
                "event: {}\ndata: {event}\n\n",
                event["type"].as_str().unwrap()
            )
        })
        .collect();
    write!(stream, "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()).unwrap();
    stream.flush().unwrap();
}

#[test]
fn accepted_socket_waits_for_delayed_request_headers() {
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    listener.set_nonblocking(true).unwrap();
    let mut client = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
    client
        .set_read_timeout(Some(Duration::from_secs(3)))
        .unwrap();
    let (stream, _) = listener.accept().unwrap();
    let (done, completion) = std::sync::mpsc::channel();
    let worker = thread::spawn(move || {
        let result = std::panic::catch_unwind(|| respond(stream));
        done.send(result.is_ok()).unwrap();
    });
    assert!(
        matches!(
            completion.recv_timeout(Duration::from_millis(100)),
            Err(std::sync::mpsc::RecvTimeoutError::Timeout)
        ),
        "accepted socket must wait for request data"
    );
    client
        .write_all(b"POST /v1/responses HTTP/1.1\r\nContent-Length: 2\r\n\r\n{}")
        .unwrap();
    let mut response = Vec::new();
    client.take(8193).read_to_end(&mut response).unwrap();
    assert!(response.len() <= 8192);
    assert!(response.starts_with(b"HTTP/1.1 200 OK\r\n"));
    assert!(completion.recv_timeout(Duration::from_secs(3)).unwrap());
    worker.join().unwrap();
}
