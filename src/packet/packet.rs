use crate::parts::{answer::Answer, header::Header, question::Question};

#[derive(Debug)]
pub struct Packet {
    pub response_buf: [u8; 512],
    pub query_buf: [u8; 512],
    pub position: usize,
}

impl Packet {
    pub fn new(query_buf: [u8; 512]) -> Self {
        Packet {
            response_buf: [0u8; 512],
            query_buf,
            position: 0,
        }
    }

    pub fn advance_ptr(&mut self) {
        if self.response_buf.len() == self.position {
            panic!("Attempted to advance while already at bound.")
        }
        self.position += 1
    }

    pub fn write_u8(&mut self, value: u8) {
        self.response_buf[self.position] = value;
        self.advance_ptr();
    }

    pub fn write_u16(&mut self, value: u16) {
        let bytes = value.to_be_bytes();
        bytes.iter().cloned().for_each(|b| self.write_u8(b));
    }

    pub fn write_u32(&mut self, value: u32) {
        let bytes = value.to_be_bytes();
        bytes.iter().cloned().for_each(|b| self.write_u8(b));
    }

    /**
     * ARG 1 -- value
     * ARG 2 -- start idx
     */
    pub fn build_octet(&mut self, items: &[(u8, u8)]) -> u8 {
        let mut octet: u8 = 0;
        items.iter().for_each(|i| {
            octet |= i.0 << (7 - i.1);
        });
        octet
    }

    pub fn write_header(&mut self, header: &Header) {
        self.write_u16(header.identifier);
        let octet_1 = self.build_octet(&[
            (header.query_response_indicator as u8, 0),
            (header.operation_code, 4),
            (header.authoritative_answer as u8, 5),
            (header.truncation as u8, 6),
            (header.recursion_desired as u8, 7),
        ]);
        println!("OCTET 1 {:08b}", octet_1);
        self.write_u8(octet_1);

        let octet_2 = self.build_octet(&[
            (header.recursion_available as u8, 0),
            (header.reserved, 3),
            (header.response_code, 4),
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
        self.write_u32(answer.rdlength.into());

        answer
            .rdata_buf
            .iter()
            .cloned()
            .for_each(|c| self.write_u8(c));
    }
}
