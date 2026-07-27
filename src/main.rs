#[allow(unused_imports)]
use std::net::UdpSocket;

use crate::{
    packet::{packet::Packet, parser::Parser},
    parts::{answer::Answer, question::Question},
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
                println!("RECEIVED {:?}", buf);
                let mut response = Packet::new(buf);
                let header = Parser::new(buf.to_vec()).parse();
                println!("header out -- {:?}", header);
                response.write_header(&header);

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
                println!("SENDING {:?}", &response.response_buf);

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
