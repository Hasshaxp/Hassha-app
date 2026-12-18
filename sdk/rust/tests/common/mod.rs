// A fake Hassha site for the tests: a listener on 127.0.0.1 that answers every request from a handler and keeps what
// it was asked. Each answer closes its connection, so every request arrives on a fresh one.
#![allow(dead_code)]

use std::collections::VecDeque;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

/// One request the site received.
#[derive(Clone, Debug)]
pub struct Asked {
    pub method: String,
    pub target: String,
    pub headers: Vec<(String, String)>,
    pub body: String,
}

impl Asked {
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }
}

/// How the site answers one request.
pub enum Answer {
    /// A status, a body and any extra headers.
    Reply(u16, String, Vec<(&'static str, &'static str)>),
    /// Holds the connection open without a word, for timeouts.
    Hang,
    /// Closes the connection without answering.
    Drop,
}

/// A JSON answer with status 200.
pub fn ok(body: &str) -> Answer {
    Answer::Reply(200, body.to_string(), vec![])
}

/// An answer with any status.
pub fn status(code: u16, body: &str) -> Answer {
    Answer::Reply(code, body.to_string(), vec![])
}

pub struct Site {
    pub url: String,
    asked: Arc<Mutex<Vec<Asked>>>,
}

impl Site {
    /// Answers each request from `handler`.
    pub fn new(handler: impl Fn(&Asked) -> Answer + Send + Sync + 'static) -> Site {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
        let url = format!("http://{}", listener.local_addr().expect("address"));
        let asked = Arc::new(Mutex::new(Vec::new()));
        let log = Arc::clone(&asked);
        let handler = Arc::new(handler);
        thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let log = Arc::clone(&log);
                let handler = Arc::clone(&handler);
                thread::spawn(move || serve(stream, &log, handler.as_ref()));
            }
        });
        Site { url, asked }
    }

    /// Answers requests in order from `answers`, then with 500 once they run out.
    pub fn queue(answers: Vec<Answer>) -> Site {
        let answers = Mutex::new(VecDeque::from(answers));
        Site::new(move |_| {
            answers
                .lock()
                .expect("answers")
                .pop_front()
                .unwrap_or_else(|| status(500, r#"{"error":"No answer left."}"#))
        })
    }

    /// Everything asked so far, in order.
    pub fn asked(&self) -> Vec<Asked> {
        self.asked.lock().expect("log").clone()
    }

    /// The paths and queries asked so far.
    pub fn targets(&self) -> Vec<String> {
        self.asked().into_iter().map(|a| a.target).collect()
    }
}

fn serve(
    stream: TcpStream,
    log: &Mutex<Vec<Asked>>,
    handler: &(dyn Fn(&Asked) -> Answer + Send + Sync),
) {
    let mut reader = BufReader::new(stream);
    let mut first = String::new();
    if reader.read_line(&mut first).is_err() {
        return;
    }
    let mut parts = first.split_whitespace();
    let method = parts.next().unwrap_or_default().to_string();
    let target = parts.next().unwrap_or_default().to_string();
    let mut headers = Vec::new();
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line).unwrap_or(0) == 0 || line.trim().is_empty() {
            break;
        }
        if let Some((k, v)) = line.split_once(':') {
            headers.push((k.trim().to_string(), v.trim().to_string()));
        }
    }
    let length = headers
        .iter()
        .find(|(k, _)| k.eq_ignore_ascii_case("content-length"))
        .and_then(|(_, v)| v.parse().ok())
        .unwrap_or(0);
    let mut body = vec![0; length];
    let _ = reader.read_exact(&mut body);
    let asked = Asked {
        method,
        target,
        headers,
        body: String::from_utf8_lossy(&body).into_owned(),
    };
    log.lock().expect("log").push(asked.clone());
    let mut stream = reader.into_inner();
    match handler(&asked) {
        Answer::Reply(code, body, extra) => {
            let mut head = format!(
                "HTTP/1.1 {code} X\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n",
                body.len()
            );
            for (k, v) in extra {
                head.push_str(&format!("{k}: {v}\r\n"));
            }
            let _ = stream.write_all(format!("{head}\r\n{body}").as_bytes());
        }
        Answer::Hang => thread::sleep(Duration::from_secs(5)),
        Answer::Drop => {}
    }
}
