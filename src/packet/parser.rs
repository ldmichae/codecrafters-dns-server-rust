use crate::{
    packet::packet::Packet,
    parts::{header::Header, question::Question},
};

pub struct Parser {
    pub buf: Vec<u8>,
    position: usize,
}

pub fn array<T: Copy, const N: usize>(slice: &[T]) -> [T; N] {
    slice
        .try_into()
        .expect("slice should have the length of the array")
}

impl Parser {
    pub fn new(buf: Vec<u8>) -> Self {
        Parser { buf, position: 0 }
    }

    pub fn advance_ptr(&mut self) {
        if self.buf.len() == self.position {
            panic!("Attempted to advance while already at bound.")
        }
        self.position += 1
    }

    pub fn parse(&self) -> (Header, Vec<Question>) {
        // Header -- 12 bytes (96 bits)
        let header_items = &self.buf[..12].to_vec();
        let mut header = Header::new();
        Header::decode_and_build(&mut header, header_items);
        // Can't know exactly how long the rest is, so need to pass it all along (512 total - 12 for header == 500)

        let questions_init: Vec<Question> = Vec::new();
        let questions = Question::decode_and_build(
            1u16,
            12,
            header.question_count,
            questions_init,
            &self.buf.to_vec(),
        );

        header.answer_record_count = questions
            .len()
            .try_into()
            .expect("QUESTION LENGTH OVERFLOW");

        (header, questions)
    }

    pub fn build_forward_queries(&self, header: &Header, questions: &[Question]) -> Vec<Packet> {
        questions
            .iter()
            .map(|q| {
                let mut query = Packet::new([0u8; 512]);
                query.write_header(header);
                query.write_question(q);
                query
            })
            .collect()
    }
}
