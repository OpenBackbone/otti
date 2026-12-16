#![allow(dead_code)]

//! Scripted fake HTTP server for API and enrollment tests.

use std::io::{ErrorKind, Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use url::Url;

use super::constant::{
    FAKE_SERVER_BIND_ADDRESS, HTTP_CONTENT_LENGTH_HEADER_PREFIX, HTTP_HEADER_TERMINATOR,
    HTTP_READ_BUFFER_BYTES, HTTP_READ_TIMEOUT_MILLISECONDS, HTTP_SCHEME_PREFIX,
    SERVER_POLL_INTERVAL_MILLISECONDS,
};

/// A fake HTTP server that answers each connection with the next scripted
/// response and records every raw request it receives.
pub struct ScriptedHttpServer {
    address: SocketAddr,
    stop: Arc<AtomicBool>,
    requests: Arc<Mutex<Vec<String>>>,
    handle: Option<JoinHandle<()>>,
}

impl ScriptedHttpServer {
    /// Starts a fake server on a loopback port with the scripted responses.
    pub fn start(responses: Vec<Vec<u8>>) -> Self {
        let listener = TcpListener::bind(FAKE_SERVER_BIND_ADDRESS).expect("bind fake server");
        listener
            .set_nonblocking(true)
            .expect("set fake server nonblocking");
        let address = listener.local_addr().expect("fake server address");
        let stop = Arc::new(AtomicBool::new(false));
        let requests = Arc::new(Mutex::new(Vec::new()));
        let thread_stop = Arc::clone(&stop);
        let thread_requests = Arc::clone(&requests);
        let handle = thread::spawn(move || {
            serve_scripted_responses(listener, thread_stop, thread_requests, responses);
        });
        Self {
            address,
            stop,
            requests,
            handle: Some(handle),
        }
    }

    /// Returns the base URL of the fake server.
    pub fn get_url(&self) -> Url {
        Url::parse(&format!("{HTTP_SCHEME_PREFIX}{}", self.address)).expect("valid fake server URL")
    }

    /// Returns the raw HTTP requests the fake server has received.
    pub fn get_requests(&self) -> Vec<String> {
        self.requests.lock().expect("requests lock").clone()
    }
}

impl Drop for ScriptedHttpServer {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

fn serve_scripted_responses(
    listener: TcpListener,
    stop: Arc<AtomicBool>,
    requests: Arc<Mutex<Vec<String>>>,
    responses: Vec<Vec<u8>>,
) {
    let mut response_index = 0;
    while !stop.load(Ordering::Relaxed) {
        match listener.accept() {
            Ok((mut stream, _)) => {
                let request = read_http_request(&mut stream);
                requests.lock().expect("requests lock").push(request);
                if let Some(response) = responses.get(response_index).or_else(|| responses.last()) {
                    let _ = stream.write_all(response);
                    let _ = stream.flush();
                }
                response_index += 1;
            }
            Err(error) if error.kind() == ErrorKind::WouldBlock => {
                thread::sleep(Duration::from_millis(SERVER_POLL_INTERVAL_MILLISECONDS));
            }
            Err(_) => break,
        }
    }
}

fn read_http_request(stream: &mut TcpStream) -> String {
    let _ = stream.set_nonblocking(false);
    let _ = stream.set_read_timeout(Some(Duration::from_millis(HTTP_READ_TIMEOUT_MILLISECONDS)));
    let mut buffer = Vec::new();
    let mut chunk = [0_u8; HTTP_READ_BUFFER_BYTES];
    loop {
        match stream.read(&mut chunk) {
            Ok(0) => break,
            Ok(read) => {
                buffer.extend_from_slice(&chunk[..read]);
                if has_complete_request(&buffer) {
                    break;
                }
            }
            Err(_) => break,
        }
    }
    String::from_utf8_lossy(&buffer).into_owned()
}

fn has_complete_request(buffer: &[u8]) -> bool {
    let Some(header_position) = buffer
        .windows(HTTP_HEADER_TERMINATOR.len())
        .position(|window| window == HTTP_HEADER_TERMINATOR)
    else {
        return false;
    };
    let header_end = header_position + HTTP_HEADER_TERMINATOR.len();
    let headers = String::from_utf8_lossy(&buffer[..header_position]).to_ascii_lowercase();
    let content_length = headers
        .lines()
        .find_map(|line| line.strip_prefix(HTTP_CONTENT_LENGTH_HEADER_PREFIX))
        .and_then(|value| value.trim().parse::<usize>().ok())
        .unwrap_or(0);
    buffer.len() >= header_end + content_length
}
