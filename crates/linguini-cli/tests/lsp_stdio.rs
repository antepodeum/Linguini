use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

struct Server(Child);

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn send(stdin: &mut ChildStdin, message: Value) {
    let body = message.to_string();
    write!(stdin, "Content-Length: {}\r\n\r\n{body}", body.len()).unwrap();
}

fn read_message(reader: &mut impl BufRead) -> Option<Value> {
    let mut length = None;
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line).unwrap() == 0 {
            return None;
        }
        if line == "\r\n" {
            break;
        }
        if let Some(size) = line.strip_prefix("Content-Length: ") {
            length = Some(size.trim().parse().unwrap());
        }
    }
    let mut body = vec![0; length.unwrap()];
    reader.read_exact(&mut body).unwrap();
    Some(serde_json::from_slice(&body).unwrap())
}

fn exercise(watching: bool) {
    let mut server = Server(
        Command::new(env!("CARGO_BIN_EXE_linguini"))
            .arg("lsp")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap(),
    );
    let mut stdin = server.0.stdin.take().unwrap();
    let mut stdout = BufReader::new(server.0.stdout.take().unwrap());
    let (tx, rx) = mpsc::channel();
    let reader = std::thread::spawn(move || {
        while let Some(message) = read_message(&mut stdout) {
            if tx.send(message).is_err() {
                break;
            }
        }
    });
    let receive = || rx.recv_timeout(Duration::from_secs(10)).unwrap();
    let capabilities = if watching {
        json!({"workspace":{"didChangeWatchedFiles":{"dynamicRegistration":true}}})
    } else {
        json!({})
    };
    send(
        &mut stdin,
        json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"capabilities":capabilities}}),
    );
    let init = receive();
    assert_eq!(init["id"], 1);
    assert!(init["result"]["capabilities"].is_object());
    send(
        &mut stdin,
        json!({"jsonrpc":"2.0","method":"initialized","params":{}}),
    );
    if watching {
        // Disconnect while a registration is still outstanding.
        let mut request = receive();
        while request["method"] == "window/logMessage" {
            request = receive();
        }
        assert_eq!(request["method"], "client/registerCapability");
        drop(stdin);
    } else {
        send(
            &mut stdin,
            json!({"jsonrpc":"2.0","method":"shutdown","id":2}),
        );
        loop {
            let response = receive();
            assert_ne!(response["method"], "client/registerCapability");
            if response["id"] == 2 {
                assert_eq!(response.get("result"), Some(&Value::Null));
                break;
            }
        }
        send(&mut stdin, json!({"jsonrpc":"2.0","method":"exit"}));
        // An editor can leave stdin open until the server has exited.
    }
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        if let Some(status) = server.0.try_wait().unwrap() {
            assert!(status.success());
            break;
        }
        assert!(Instant::now() < deadline, "language server did not exit");
        std::thread::sleep(Duration::from_millis(10));
    }
    reader.join().unwrap();
    for message in rx {
        assert_ne!(message["method"], "client/registerCapability");
    }
}

#[test]
fn exit_notification_terminates_without_waiting_for_eof() {
    exercise(false);
}

#[test]
fn eof_does_not_wait_for_unanswered_watcher_registration() {
    exercise(true);
}
