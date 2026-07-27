use crate::packet::parser::array;

#[derive(Debug)]
pub struct Header {
    pub identifier: u16,
    pub query_response_indicator: bool,
    // 4 bits
    pub operation_code: u8,
    pub authoritative_answer: bool,
    pub truncation: bool,
    pub recursion_desired: bool,
    pub recursion_available: bool,
    // 3 bits
    pub reserved: u8,
    // 4 bits
    pub response_code: u8,
    pub question_count: u16,
    pub answer_record_count: u16,
    pub authority_record_count: u16,
    pub additional_record_count: u16,
}

impl Header {
    pub fn new() -> Self {
        Header {
            identifier: 0,
            query_response_indicator: false,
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
        }
    }

    pub fn decode_and_build(&mut self, buf: [u8; 12]) {
        let identifier_bufs: [u8; 2] = array(&buf[..2]);
        let flags: [u8; 2] = array(&buf[2..4]);
        let qd_count: [u8; 2] = array(&buf[4..6]);
        // let an_count: [u8; 2] = array(&buf[6..8]);
        let ns_count: [u8; 2] = array(&buf[8..10]);
        let ar_count: [u8; 2] = array(&buf[10..12]);

        self.identifier = u16::from_be_bytes(identifier_bufs);
        self.decode_and_set_flags(flags);
        self.question_count = u16::from_be_bytes(qd_count);
        self.answer_record_count = u16::from_be_bytes([1u8, 1u8]);
        self.authority_record_count = u16::from_be_bytes(ns_count);
        self.additional_record_count = u16::from_be_bytes(ar_count);
    }

    fn get_shifted_bits(&self, octet: u8, shift_left: u8, shift_right: u8) -> u8 {
        octet << shift_left >> shift_right
    }

    pub fn decode_and_set_flags(&mut self, flags: [u8; 2]) {
        // let query_response_indicator: bool = self.get_shifted_bits(flags[0], 0, 7) != 0;
        let operation_code: u8 = self.get_shifted_bits(flags[0], 1, 4);
        // let authoritative_answer: bool = self.get_shifted_bits(flags[0], 5, 7) != 0;
        // let truncation: bool = self.get_shifted_bits(flags[0], 6, 7) != 0;
        let recursion_desired: bool = self.get_shifted_bits(flags[0], 7, 7) != 0;
        println! {"FLAGS[0] IN {:08b}", flags[0]};
        println! {"OPCODE {:04b}", flags[0] << 1 >> 4};

        // let recursion_available: bool = self.get_shifted_bits(flags[1], 0, 7) != 0;
        // let reserved: u8 = self.get_shifted_bits(flags[1], 1, 5);
        let response_code: u8 = if operation_code == 0 { 0 } else { 4 };
        println!(
            "RESPONSE CODE CHECK... op_code == 0? {:?}... rcode {:?}",
            operation_code == 0,
            response_code
        );

        self.query_response_indicator = true;
        self.operation_code = operation_code;
        self.authoritative_answer = false;
        self.truncation = false;
        self.recursion_desired = recursion_desired;
        self.recursion_available = false;
        self.reserved = 0;
        self.response_code = response_code;
    }
}

impl Default for Header {
    fn default() -> Self {
        Self::new()
    }
}
