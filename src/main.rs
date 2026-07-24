#[allow(unused_imports)]
use std::net::UdpSocket;

use crate::{packet::packet::Packet, parts::header::Header};

pub mod packet;
pub mod parts;
pub mod spec;

fn main() {
    // You can use print statements as follows for debugging, they'll be visible when running tests.
    let udp_socket = UdpSocket::bind("127.0.0.1:2053").expect("Failed to bind to address");
    let mut buf = [0; 512];
    loop {
        let mut response = Packet::new();
        match udp_socket.recv_from(&mut buf) {
            Ok((_size, source)) => {
                let header = Header {
                    identifier: 1234,
                    query_response_indicator: true,
                    operation_code: 0,
                    authoritative_answer: false,
                    truncation: false,
                    recursion_desired: false,
                    recursion_available: false,
                    reserved: 0,
                    response_code: 0,
                    question_count: 0,
                    answer_record_count: 0,
                    authority_record_count: 0,
                    additional_record_count: 0,
                };

                response.write_header(&header);

                udp_socket
                    .send_to(&response.buf, source)
                    .expect("Failed to send response");
            }
            Err(e) => {
                eprintln!("Error receiving data: {}", e);
                break;
            }
        }
    }
}
