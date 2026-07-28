#[allow(unused_imports)]
use std::net::UdpSocket;

use crate::{
    packet::{packet::Packet, parser::Parser},
    parts::answer::Answer,
};

pub mod packet;
pub mod parts;
pub mod spec;

fn main() {
    let udp_socket = UdpSocket::bind("127.0.0.1:2053").expect("Failed to bind to address");
    let mut buf = [0; 512];
    loop {
        match udp_socket.recv_from(&mut buf) {
            Ok((_size, source)) => {
                println!("RECEIVED {:?}", buf[..75].to_vec());
                let mut response = Packet::new(buf);
                let buf_vec = buf.to_vec();
                let (header, questions) = Parser::new(buf_vec).parse();
                response.write_header(&header);
                questions.iter().for_each(|q| {
                    println!("WRITING Q");
                    response.write_question(q);
                });
                questions.iter().for_each(|q| {
                    let mut answer = Answer::new(
                        &q.name_buf,
                        spec::type_resource::TypeResource::A,
                        spec::class_resource::ClassResource::IN,
                        60,
                        "8.8.8.8".to_string(),
                    );
                    println!("WRITING A");
                    response.write_answer(&mut answer);
                });

                println!("SENDING {:?}", response.response_buf[..200].to_vec());

                udp_socket
                    .send_to(&response.response_buf, source)
                    .expect("Failed to send response");
            }
            Err(e) => {
                eprintln!("Error receiving data: {}", e);
                break;
            }
        }
    }
}
