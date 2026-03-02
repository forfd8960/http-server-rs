use std::io::{self, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;

fn handle_client(mut stream: TcpStream) -> io::Result<()> {
    let peer_addr = stream.peer_addr()?;
    println!(
        "[Thread {:?}] New connection from: {}",
        thread::current().id(),
        peer_addr
    );

    let mut buffer = [0u8; 1024];

    loop {
        let bytes_read = stream.read(&mut buffer)?;

        if bytes_read == 0 {
            println!(
                "[Thread {:?}] Connection closed: {}",
                thread::current().id(),
                peer_addr
            );
            break;
        }

        println!(
            "[Thread {:?}] Echoing {} bytes from {}",
            thread::current().id(),
            bytes_read,
            peer_addr
        );

        stream.write_all(&buffer[..bytes_read])?;
    }

    Ok(())
}

fn main() -> io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:8080")?;
    println!("Multi-threaded echo server listening on 127.0.0.1:8080");

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                // Spawn a new thread for each client
                thread::spawn(move || {
                    if let Err(e) = handle_client(stream) {
                        eprintln!("Client error: {}", e);
                    }
                });
            }
            Err(e) => eprintln!("Failed to accept connection: {}", e),
        }
    }

    Ok(())
}
