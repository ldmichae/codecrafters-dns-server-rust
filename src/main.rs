#[allow(unused_imports)]
use std::net::UdpSocket;

use crate::{
    packet::{packet::Packet, parser::array},
    parts::{answer::Answer, header::Header, question::Question},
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
                let mut response = Packet::new(buf);
                let mut res_header = Header::new();
                let header_buf: [u8; 12] = array(&buf[..12]);
                Header::decode_and_build(&mut res_header, header_buf);
                response.write_header(&res_header);

                let mut question = Question::new(
                    "codecrafters.io".to_string(),
                    spec::type_resource::TypeResource::A,
                    spec::class_resource::ClassResource::IN,
                );

                response.write_question_name(&mut question);
                response.write_question_type(&mut question);
                response.write_question_class(&mut question);

                let mut answer = Answer::new(
                    "codecrafters.io".to_string(),
                    spec::type_resource::TypeResource::A,
                    spec::class_resource::ClassResource::IN,
                    60,
                    "8.8.8.8".to_string(),
                );

                response.write_answer(&mut answer);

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
