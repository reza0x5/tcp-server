use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

/// Alamat tempat server mendengarkan koneksi.
const SERVER_ADDRESS: &str = "127.0.0.1:7878";

/// Ukuran buffer untuk menampung data yang dibaca dari client.
const BUFFER_SIZE: usize = 1024;

fn main() -> std::io::Result<()> {
    let listener = TcpListener::bind(SERVER_ADDRESS)?;
    println!("Server berjalan di {SERVER_ADDRESS}");

    for connection in listener.incoming() {
        match connection {
            Ok(stream) => {
                if let Err(error) = handle_client(stream) {
                    eprintln!("Koneksi error: {error}");
                }
            }
            Err(error) => eprintln!("Gagal menerima koneksi: {error}"),
        }
    }

    Ok(())
}

/// Melayani satu client: baca data yang masuk, lalu kirim balik (echo).
fn handle_client(mut stream: TcpStream) -> std::io::Result<()> {
    let mut buffer = [0u8; BUFFER_SIZE];

    loop {
        let bytes_read = stream.read(&mut buffer)?;
        if bytes_read == 0 {
            break; // client menutup koneksi
        }
        stream.write_all(&buffer[..bytes_read])?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn echoes_bytes() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();

        let server = std::thread::spawn(move || {
            let (stream, _) = listener.accept().unwrap();
            handle_client(stream).unwrap();
        });

        let mut client = TcpStream::connect(address).unwrap();
        client.write_all(b"halo\n").unwrap();

        let mut response = [0u8; 5];
        client.read_exact(&mut response).unwrap();
        assert_eq!(&response, b"halo\n");

        drop(client);
        server.join().unwrap();
    }
}
