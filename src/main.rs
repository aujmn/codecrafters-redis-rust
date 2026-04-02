use std::{io::Write, net::TcpListener};

use anyhow::Result;
use bytes::{BufMut, BytesMut};

fn main() -> Result<()> {
    eprintln!("Logs from your program will appear here!");

    let listener = TcpListener::bind("127.0.0.1:6379").unwrap();

    let mut buf = BytesMut::with_capacity(2048);

    for stream in listener.incoming() {
        match stream {
            Ok(mut stream) => {
                buf.put(&b"+PONG\r\n"[..]); // carriage return? wow
                stream.write_all(&buf.split())?;
            }
            Err(e) => {
                println!("error: {}", e);
            }
        }
    }

    Ok(())
}
