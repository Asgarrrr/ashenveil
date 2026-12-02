use std::io::Read;
use std::net::SocketAddr;

use super::super::super::verify::test_repo::TestRepo;
use super::*;

fn start(repo: &TestRepo) -> SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let web = repo.root().join("web");
    thread::spawn(move || serve(listener, web));
    address
}

/// The whole response to a GET of `target`.
fn get(address: SocketAddr, target: &str) -> String {
    let mut stream = TcpStream::connect(address).unwrap();
    write!(stream, "GET {target} HTTP/1.1\r\nHost: localhost\r\n\r\n").unwrap();
    let mut response = String::new();
    stream.read_to_string(&mut response).unwrap();
    response
}

#[test]
fn page_module_and_wasm_are_served_with_their_types() {
    let repo = TestRepo::new();
    repo.write("web/index.html", "<p>page</p>");
    repo.write("web/build/main.js", "export {};");
    repo.write("web/pkg/ash_wasm_bg.wasm", "wasm");
    let address = start(&repo);
    for (target, content_type, body) in [
        ("/", "text/html; charset=utf-8", "<p>page</p>"),
        ("/build/main.js?v=1", "text/javascript", "export {};"),
        ("/pkg/ash_wasm_bg.wasm", "application/wasm", "wasm"),
    ] {
        let response = get(address, target);
        assert!(response.starts_with("HTTP/1.1 200 OK\r\n"), "{response}");
        assert!(
            response.contains(&format!("\r\nContent-Type: {content_type}\r\n")),
            "{response}"
        );
        assert!(response.ends_with(&format!("\r\n\r\n{body}")), "{response}");
    }
}

#[test]
fn path_out_of_the_web_directory_is_refused() {
    let repo = TestRepo::new();
    repo.write("secret.txt", "secret");
    repo.write("web/index.html", "<p>page</p>");
    let address = start(&repo);
    for target in ["/../secret.txt", "/build/../../secret.txt", "//secret.txt"] {
        let response = get(address, target);
        assert!(
            response.starts_with("HTTP/1.1 404 "),
            "{target}: {response}"
        );
    }
}
