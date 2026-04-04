use std::{io::Write, net::TcpListener};

use anyhow::Result;
use bytes::{BufMut, BytesMut};

fn main() -> Result<()> {
    println!("Logs from your program will appear here!");

    let listener = TcpListener::bind("127.0.0.1:6379").unwrap();

    let mut buf = BytesMut::with_capacity(2048);

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => handle_stream(stream, &mut buf)?,
            Err(e) => {
                println!("error: {}", e);
            }
        }
    }

    Ok(())
}

// todo: handle commands case-insensitively
fn handle_stream(mut stream: std::net::TcpStream, buf: &mut BytesMut) -> Result<()> {
    stream.write_all(&prepare_buffer(buf))?;
    Ok(())
}

const PING_RESPONSE: &[u8; 7] = b"+PONG\r\n";

fn prepare_buffer(buf: &mut BytesMut) -> BytesMut {
    buf.put(&PING_RESPONSE[..]);
    buf.split()
}
