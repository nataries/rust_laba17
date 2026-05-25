use std::io::{Read, Write};
use std::net::TcpStream;
use std::env;

fn main() -> std::io::Result<()> {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("Используйте: cargo run --bin tcp_client PING");
        std::process::exit(1);
    }
    
    let mut stream = TcpStream::connect("127.0.0.1:8080")?;
    stream.write_all(args[1].as_bytes())?;
    
    let mut buffer = [0; 1024];
    let n = stream.read(&mut buffer)?;
    println!("{}", String::from_utf8_lossy(&buffer[..n]));
    
    Ok(())
}