use std::net::UdpSocket;

fn main() -> std::io::Result<()> {
    let socket = UdpSocket::bind("127.0.0.1:9000")?;
    println!("UDP сервер запущен на 127.0.0.1:9000");
    
    let mut buf = [0; 1024];
    loop {
        let (n, addr) = socket.recv_from(&mut buf)?;
        let msg = String::from_utf8_lossy(&buf[..n]);
        println!("Получено: {}", msg);
        socket.send_to(format!("RECEIVED: {}", msg).as_bytes(), addr)?;
    }
}