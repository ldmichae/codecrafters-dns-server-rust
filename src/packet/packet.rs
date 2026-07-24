use crate::parts::{answer::Answer, header::Header, question::Question};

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

    pub fn write_u32(&mut self, value: u32) {
        let [h1, h2, h3, h4] = value.to_be_bytes();
        self.write_u8(h1);
        self.write_u8(h2);
        self.write_u8(h3);
        self.write_u8(h4);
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

    pub fn write_question_name(&mut self, question: &mut Question) {
        question
            .name_buf
            .iter()
            .cloned()
            .for_each(|c| self.write_u8(c));
    }

    pub fn write_question_type(&mut self, question: &mut Question) {
        self.write_u16(question.type_resource as u16);
    }

    pub fn write_question_class(&mut self, question: &mut Question) {
        self.write_u16(question.class_resource as u16);
    }

    pub fn write_answer(&mut self, answer: &mut Answer) {
        answer
            .name_buf
            .iter()
            .cloned()
            .for_each(|c| self.write_u8(c));

        self.write_u16(answer.type_resource as u16);
        self.write_u16(answer.class_resource as u16);
        self.write_u32(answer.ttl);
        self.write_u16(answer.rdlength);

        answer
            .rdata_buf
            .iter()
            .cloned()
            .for_each(|c| self.write_u8(c));
    }
}

impl Default for Packet {
    fn default() -> Self {
        Self::new()
    }
}
