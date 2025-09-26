use tokio::net::TcpListener;
use tokio::io::AsyncReadExt;
use bytes::BytesMut;

#[tokio::main]
async fn main() -> Result<(), std::io::Error>{
    let listener = TcpListener::bind("127.0.0.1:8000").await?;
    loop {
        let (mut socket, _) = listener.accept().await?;
        println!("connect accepted {:?}", socket);

        let mut buf = BytesMut::with_capacity(1024);
        socket.read_buf(&mut buf).await?;
        println!("buffer: {:?}", buf);
    }

    Ok(())
}