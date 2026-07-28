use std::net::UdpSocket;

use crate::packet::packet::Packet;

pub fn forward_query(forward_addr: &String, forward_query: &Packet) -> [u8; 512] {
    let socket = UdpSocket::bind(forward_addr).expect("FAILED TO BIND TO FORWARD ADDR");
    socket
        .send_to(&forward_query.response_buf, forward_addr)
        .expect("Error sending datagram");
    println!("Sent OK");
    let mut recv_buf = [0u8; 512];
    match socket.recv_from(&mut recv_buf) {
        Ok((size, _addr)) => {
            println!("received {size} bytes {:?}", &recv_buf[..size]);
        }
        Err(e) => println!("recv function failed: {e:?}"),
    }
    recv_buf
}
