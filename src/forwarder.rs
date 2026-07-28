use std::{
    net::{SocketAddr, UdpSocket},
    str::FromStr,
};

use crate::packet::packet::Packet;

pub fn forward_query(forward_addr: &String, forward_query: &Packet) -> [u8; 512] {
    let socket_addr = SocketAddr::from_str(forward_addr).expect("bad forward addr");
    let socket_addr_use = "0.0.0.0:".to_owned() + &socket_addr.port().to_string();
    let socket = UdpSocket::bind(socket_addr_use).expect("Could not bind to forward addr");
    println!("Forwarding query {:?}", forward_query);
    socket
        .send_to(&forward_query.response_buf, forward_addr)
        .expect("Error sending datagram");
    println!("Sent OK");
    let mut recv_buf = [0u8; 512];
    match socket.recv_from(&mut recv_buf) {
        Ok((size, addr)) => {
            println!("Received forward response at {}", addr);
            println!("received {size} bytes {:?}", &recv_buf[..size]);
        }
        Err(e) => println!("recv function failed: {e:?}"),
    }
    recv_buf
}
