use std::io::{Read, Write};
use std::net::TcpListener;

fn main() -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:8080")?;
    println!("TCP сервер запущен на 127.0.0.1:8080");

    for stream in listener.incoming() {
        let mut stream = stream?;
        let mut buffer = [0; 1024];
        let n = stream.read(&mut buffer)?;
        let cmd = String::from_utf8_lossy(&buffer[..n]).trim().to_string();
        
        let response = match cmd.as_str() {
            "PING" => "PONG",
            "HELLO" => "HELLO CLIENT",
            _ => "UNKNOWN COMMAND",
        };
        
        stream.write_all(response.as_bytes())?;
    }
    Ok(())
}