use crate::{
    packet::packet::Packet,
    parts::{answer::Answer, header::Header, question::Question},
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

    pub fn parse(&self) -> (Header, Vec<Question>, Vec<Answer>) {
        let mut header = Header::new();
        Header::decode_and_build(&mut header, &self.buf.to_vec());
        let questions_init: Vec<Question> = Vec::new();
        if header.question_count > 0 {
            let (questions, answer_start_idx) = Question::decode_and_build(
                1u16,
                12,
                header.question_count,
                questions_init,
                &self.buf.to_vec(),
            );

            let answers_init: Vec<Answer> = Vec::new();
            let mut answers = Vec::<Answer>::new();
            if header.answer_record_count > 0 {
                answers = Answer::decode_and_build(
                    0,
                    answer_start_idx,
                    header.answer_record_count,
                    answers_init,
                    &self.buf,
                );
            }
            (header, questions, answers)
        } else {
            (header, Vec::<Question>::new(), Vec::<Answer>::new())
        }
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
