use std::net::UdpSocket;
use std::env;

fn main() -> std::io::Result<()> {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("Используйте: cargo run --bin udp_client \"Hello\"");
        std::process::exit(1);
    }
    
    let socket = UdpSocket::bind("127.0.0.1:0")?;
    socket.send_to(args[1].as_bytes(), "127.0.0.1:9000")?;
    
    let mut buf = [0; 1024];
    let (n, _) = socket.recv_from(&mut buf)?;
    println!("{}", String::from_utf8_lossy(&buf[..n]));
    
    Ok(())
}