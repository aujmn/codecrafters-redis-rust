use std::{
    io::{Read, Write},
    net::{TcpListener, TcpStream},
};

use anyhow::Result;

fn main() -> Result<()> {
    println!("Logs from your program will appear here!");

    let listener = TcpListener::bind("127.0.0.1:6379").unwrap();

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => handle_stream(stream)?,
            Err(e) => {
                println!("error: {}", e);
            }
        }
    }

    Ok(())
}

// todo: handle commands case-insensitively
fn handle_stream(mut stream: TcpStream) -> Result<()> {
    let mut input = [0; 128];
    loop {
        let size = stream.read(&mut input)?;
        println!("Read {} bytes from stream", size);
        if size == 0 {
            break;
        }
        stream.write_all(&PING_RESPONSE[..])?;
    }
    Ok(())
}

const PING_RESPONSE: &[u8; 7] = b"+PONG\r\n";
