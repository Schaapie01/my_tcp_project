use std::net::UdpSocket;

fn main() {
    let socket = UdpSocket::bind("127.0.0.1:34254").expect("couldn't bind to address");
    let socket2 = UdpSocket::bind("127.0.0.1:7878").expect("couldn't bind to address");
    socket.connect("127.0.0.1:7878").unwrap();
    socket.send(&[0, 1, 2]).unwrap();
    let mut buf = [0; 10];
    match socket2.recv(&mut buf) {
        Ok(received) => println!("received {received} bytes {:?}", &buf[..received]),
        Err(e) => println!("recv function failed: {e:?}"),
    }
}
