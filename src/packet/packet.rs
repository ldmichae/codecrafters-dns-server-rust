use crate::parts::header::Header;

#[derive(Debug)]
pub struct Packet {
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
        self.advance_ptr();
    }

    pub fn write_u16(&mut self, value: u16) {
        let [high, low] = value.to_be_bytes();
        self.write_u8(high);
        self.write_u8(low);
    }

    pub fn build_octet(&mut self, items: &[(u8, u8)]) -> u8 {
        let mut octet: u8 = 0;
        items.iter().for_each(|i| {
            octet |= i.0 << (8 - i.1);
        });
        octet
    }

    pub fn write_header(&mut self, header: &Header) {
        self.write_u16(header.identifier);
        let octet_1 = self.build_octet(&[
            (header.query_response_indicator as u8, 1),
            (header.operation_code, 4),
            (header.authoritative_answer as u8, 1),
            (header.truncation as u8, 1),
            (header.recursion_desired as u8, 1),
        ]);
        self.write_u8(octet_1);

        let octet_2 = self.build_octet(&[
            (header.recursion_available as u8, 1),
            (header.reserved, 4),
            (header.response_code, 3),
        ]);
        self.write_u8(octet_2);

        self.write_u16(header.question_count);
        self.write_u16(header.answer_record_count);
        self.write_u16(header.authority_record_count);
        self.write_u16(header.additional_record_count);
    }
}

impl Default for Packet {
    fn default() -> Self {
        Self::new()
    }
}
