use std::net::UdpSocket;

use crate::packet::packet::Packet;

pub fn forward_query(forward_addr: &String, forward_query: &Packet) -> [u8; 512] {
    let socket = UdpSocket::bind("127.0.0.1:0").expect("FAILED TO BIND TO FORWARD ADDR");
    socket
        .send_to(&forward_query.response_buf, forward_addr)
        .expect("Error sending datagram");
    println!("Sent OK");
    let mut recv_buf = [0u8; 512];
    socket.recv_from(&mut recv_buf).expect("no data");
    recv_buf
}
