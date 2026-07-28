use std::env::args;
#[allow(unused_imports)]
use std::net::UdpSocket;

use crate::{
    forwarder::forward_query,
    packet::{packet::Packet, parser::Parser},
    parts::answer::Answer,
};

pub mod forwarder;
pub mod packet;
pub mod parts;
pub mod spec;

fn main() {
    let resolver_addr = &args().collect::<Vec<_>>()[2];
    let udp_socket = UdpSocket::bind("127.0.0.1:2053").expect("Failed to bind to address");
    let _ = udp_socket.set_write_timeout(None);
    let _ = udp_socket.set_read_timeout(None);
    let mut buf = [0; 512];
    loop {
        match udp_socket.recv_from(&mut buf) {
            Ok((_size, source)) => {
                println!("SRC {} - RECEIVED {:?}", source, buf[..75].to_vec());
                let mut response = Packet::new(buf);
                let parser = Parser::new(buf.to_vec());
                let (header, questions) = parser.parse();
                let mut forward_query_results = Vec::<[u8; 512]>::new();
                if !resolver_addr.is_empty() {
                    let forward_queries = parser.build_forward_queries(&header, &questions);
                    forward_queries.iter().for_each(|q| {
                        let forward_res = forward_query(&udp_socket, resolver_addr, q);
                        let fq_parser = Parser::new(forward_res.to_vec());
                        let (fq_header, fq_questions) = fq_parser.parse();
                        println!("OK -- Got forward result");
                        println!("fqh {:?}", fq_header);
                        forward_query_results.push(forward_res);
                        response.write_header(&fq_header);
                        fq_questions.iter().for_each(|q| {
                            response.write_question(q);
                        });
                    });
                } else {
                    response.write_header(&header);
                    questions.iter().for_each(|q| {
                        println!("writing question");
                        response.write_question(q);
                    });
                    questions.iter().for_each(|q| {
                        println!("writing answer");
                        let mut answer = Answer::new(
                            &q.name_buf,
                            spec::type_resource::TypeResource::A,
                            spec::class_resource::ClassResource::IN,
                            60,
                            "8.8.8.8".to_string(),
                        );
                        response.write_answer(&mut answer);
                    });
                }

                println!(
                    "SENDING to {} -- {:?}",
                    source,
                    response.response_buf[..200].to_vec()
                );

                udp_socket
                    .send_to(&response.response_buf, source)
                    .expect("Failed to send response");

                println!("sent");
            }
            Err(e) => {
                eprintln!("Error receiving data: {}", e);
                break;
            }
        }
    }
}
