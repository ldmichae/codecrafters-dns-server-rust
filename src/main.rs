#[allow(unused_imports)]
use std::net::UdpSocket;

#[derive(Debug)]
struct Header {
    identifier: u16,
    query_response_indicator: bool,
    operation_code: u8,
    authoritative_answer: bool,
    truncation: bool,
    recursion_desired: bool,
    recursion_available: bool,
    reserved: u8,
    response_code: u8,
    question_count: u16,
    answer_record_count: u16,
    authority_record_count: u16,
    additional_record_count: u16,
}

struct Packet {
    pub buf: [u8; 512],
    pub position: usize,
}

impl Packet {
    pub fn new() -> Self {
        Packet {
            buf: [0u8; 512],
            position: 0,
        }
    }

    pub fn advance_ptr(&mut self) {
        if self.buf.len() == self.position {
            panic!("Attempted to advance while already at bound.")
        }
        self.position += 1
    }

    pub fn write_u8(&mut self, value: u8) {
        self.buf[self.position] = value;
        println!("Writing {} at idx {}", value, self.position);
        self.advance_ptr();
    }

    pub fn write_u16(&mut self, value: u16) {
        let [high, low] = value.to_be_bytes();
        self.write_u8(high);
        self.write_u8(low);
    }

    pub fn write_bool(&mut self, value: bool) {
        let bit = (value as u8) << 7;
        self.write_u8(bit);
    }

    pub fn write_header(&mut self, header: &Header) {
        self.write_u16(header.identifier);
        self.write_bool(header.query_response_indicator);
        self.write_u8(header.operation_code << 3);
        self.write_bool(header.authoritative_answer);
        self.write_bool(header.truncation);
        self.write_bool(header.recursion_desired);
        self.write_bool(header.recursion_available);
        self.write_u8(header.reserved << 4);
        self.write_u8(header.response_code << 3);
        self.write_u16(header.question_count);
        self.write_u16(header.answer_record_count);
        self.write_u16(header.authority_record_count);
        self.write_u16(header.additional_record_count);
    }
}

fn main() {
    // You can use print statements as follows for debugging, they'll be visible when running tests.
    println!("Logs from your program will appear here!");

    let udp_socket = UdpSocket::bind("127.0.0.1:2053").expect("Failed to bind to address");
    let mut buf = [0; 512];
    loop {
        let mut response = Packet::new();
        match udp_socket.recv_from(&mut buf) {
            Ok((size, source)) => {
                println!("Received {} bytes from {}", size, source);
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

                println!("BUF OUT {:?}", response.buf);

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
