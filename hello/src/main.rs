use crate::error::{HelloError, HelloResult};
use crate::header::{Header, Status, write_headers, write_status};
use hello::ThreadPool;
use std::fs::File;
use std::time::Duration;
use std::{
    io,
    io::{BufReader, prelude::*},
    net::{TcpListener, TcpStream},
    thread,
};

mod error;
mod header;

fn main() {
    let Ok(pool) = ThreadPool::build(4) else {
        println!("Thread pool creation error : size is zero");
        return;
    };

    let listener = TcpListener::bind("127.0.0.1:7878").unwrap();

    for stream in listener.incoming() {
        let stream = stream.unwrap();
        pool.execute(|| {
            if let Err(e) = handle_connection(stream) {
                log_error(e);
            }
        });
    }
}

fn log_error(e: HelloError) {
    match e {
        HelloError::ClientConnectionClosed => {
            println!("Connection closed");
        }
    }
}

fn handle_connection(stream: TcpStream) -> HelloResult<()> {
    let buf_reader = BufReader::new(&stream);
    let http_request: Vec<_> = buf_reader
        .lines()
        .map(|result| result.unwrap())
        .take_while(|line| !line.is_empty())
        .collect();

    let Some(header) = http_request.get(0) else {
        return Ok(());
    };

    match header.as_str() {
        "GET / HTTP/1.1" => write_response(stream, "hello.html", Status::Ok),
        "GET /sleep HTTP/1.1" => {
            thread::sleep(Duration::from_secs(5));
            write_response(stream, "hello.html", Status::Ok)
        }
        _ => write_response(stream, "404.html", Status::NotFound),
    }
}

fn write_response(mut stream: TcpStream, file: &str, status: Status) -> HelloResult<()> {
    let mut file = File::open(format!("src/{file}"))?;

    write_status(&mut stream, status);

    let headers = vec![
        Header::new("Content-Type", "text/html"),
        Header::new("Content-Length", &file.metadata()?.len().to_string()),
    ];
    write_headers(&mut stream, headers)?;

    io::copy(&mut file, &mut stream)?;

    Ok(())
}
