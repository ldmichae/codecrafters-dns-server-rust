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
                let mut response = Packet::new(buf);
                let parser = Parser::new(buf.to_vec());
                let (header, questions, answers) = parser.parse();
                let mut fq_answers = Vec::<Vec<Answer>>::new();
                let mut res_header = header.clone();
                res_header.query_response_indicator = true;
                if !resolver_addr.is_empty() {
                    let forward_queries = parser.build_forward_queries(&header, &questions);
                    forward_queries.iter().for_each(|q| {
                        let forward_res = forward_query(resolver_addr, q);
                        let fq_parser = Parser::new(forward_res.to_vec());
                        let (_fq_header, _fq_questions, fq_answers_local) = fq_parser.parse();
                        if !fq_answers_local.is_empty() {
                            fq_answers.push(fq_answers_local)
                        };
                    });
                    res_header.answer_record_count = questions
                        .len()
                        .try_into()
                        .expect("FQ ANSWER LENGTH OVERFLOW");
                    response.write_header(&res_header);
                    questions.iter().for_each(|q| {
                        response.write_question(q);
                    });
                    fq_answers.concat().iter().for_each(|a| {
                        response.write_answer(a);
                    });
                } else {
                    res_header.answer_record_count =
                        questions.len().try_into().expect("QUESTION LEN OVERFLOW");
                    response.write_header(&res_header);
                    questions.iter().for_each(|q| {
                        response.write_question(q);
                    });
                    questions.iter().for_each(|q| {
                        let answer = Answer::new(
                            &q.name_buf,
                            spec::type_resource::TypeResource::A,
                            spec::class_resource::ClassResource::IN,
                            60,
                            "8.8.8.8".to_string(),
                        );
                        response.write_answer(&answer);
                    });
                    answers.iter().for_each(|a| {
                        response.write_answer(a);
                    });
                }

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
