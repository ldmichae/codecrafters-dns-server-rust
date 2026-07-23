#[allow(unused_imports)]
use std::net::UdpSocket;
use std::str::from_utf8;

struct Header {
    identifier: u16,
    query_response_indicator: u8,
    operation_code: u8,
    authoritative_answer: u8,
    truncation: u8,
    recursion_desired: u8,
    recursion_available: u8,
    reserved: u8,
    response_code: u8,
    question_count: u16,
    answer_record_count: u16,
    authority_record_count: u16,
    additional_record_count: u16,
}

impl Header {
    pub fn to_buf(&self) -> Vec<u8> {
        let identifier_bytes = self.identifier.to_be_bytes();
        let query_response_indicator = self.query_response_indicator.to_be_bytes();
        let operation_code = self.operation_code.to_be_bytes();
        let authoritative_answer = self.authoritative_answer.to_be_bytes();
        let truncation = self.truncation.to_be_bytes();
        let recursion_desired = self.recursion_desired.to_be_bytes();
        let recursion_available = self.recursion_available.to_be_bytes();
        let reserved = self.reserved.to_be_bytes();
        let response_code = self.response_code.to_be_bytes();
        let question_count = self.question_count.to_be_bytes();
        let answer_record_count = self.answer_record_count.to_be_bytes();
        let authority_record_count = self.authority_record_count.to_be_bytes();
        let additional_record_count = self.additional_record_count.to_be_bytes();

        [
            &identifier_bytes[..],
            &query_response_indicator[..],
            &operation_code[..],
            &authoritative_answer[..],
            &truncation[..],
            &recursion_desired[..],
            &recursion_available[..],
            &reserved[..],
            &response_code[..],
            &question_count[..],
            &answer_record_count[..],
            &authority_record_count[..],
            &additional_record_count[..],
        ]
        .concat()
    }
}

fn main() {
    // You can use print statements as follows for debugging, they'll be visible when running tests.
    println!("Logs from your program will appear here!");

    let udp_socket = UdpSocket::bind("127.0.0.1:2053").expect("Failed to bind to address");
    let mut buf = [0; 512];
    loop {
        match udp_socket.recv_from(&mut buf) {
            Ok((size, source)) => {
                println!("Received {} bytes from {}", size, source);
                let header = Header {
                    identifier: 1234,
                    query_response_indicator: 1,
                    operation_code: 0,
                    authoritative_answer: 0,
                    truncation: 0,
                    recursion_desired: 0,
                    recursion_available: 0,
                    reserved: 0,
                    response_code: 0,
                    question_count: 0,
                    answer_record_count: 0,
                    authority_record_count: 0,
                    additional_record_count: 0,
                }
                .to_buf();

                println!("BUF OUT {:?}", header);

                udp_socket
                    .send_to(&header, source)
                    .expect("Failed to send response");
            }
            Err(e) => {
                eprintln!("Error receiving data: {}", e);
                break;
            }
        }
    }
}
