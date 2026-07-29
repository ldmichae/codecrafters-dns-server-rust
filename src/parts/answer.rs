use crate::{
    packet::parser::array,
    parts::question::build_name_buf,
    spec::{
        class_resource::{ClassResource, match_class_resource},
        type_resource::{TypeResource, match_type_resource},
    },
};

#[derive(Debug, Clone)]
pub struct Answer {
    pub name_buf: Vec<u8>,
    pub type_resource: TypeResource,
    pub class_resource: ClassResource,
    pub ttl: u32,
    pub rdlength: u16,
    pub rdata_buf: Vec<u8>,
}

impl Answer {
    pub fn new(
        name_buf: &[u8],
        type_resource: TypeResource,
        class_resource: ClassResource,
        ttl: usize,
        rdata: String,
    ) -> Self {
        let rdata_buf = build_name_buf(&rdata, false);
        Answer {
            name_buf: name_buf.to_vec(),
            type_resource,
            class_resource,
            ttl: ttl.try_into().expect("TTL OVERFLOW"),
            rdlength: (rdata_buf.len() / 2).try_into().expect("RDLENGTH OVERFLOW"),
            rdata_buf,
        }
    }

    pub fn decode_and_build(
        current_answer: u16,
        starting_index: usize,
        answer_count: u16,
        mut answers: Vec<Answer>,
        buf: &[u8],
    ) -> Vec<Answer> {
        let working_buffer = buf[starting_index..].to_vec();
        let null_ptr_idx = working_buffer.iter().position(|v| *v == 0).unwrap();
        let label_buf: Vec<u8> = working_buffer[..(null_ptr_idx + 1)].to_vec();

        let type_resource_buf: [u8; 2] =
            array(&working_buffer[(null_ptr_idx + 1)..(null_ptr_idx + 3)]);
        let class_resource_buf: [u8; 2] =
            array(&working_buffer[(null_ptr_idx + 3)..(null_ptr_idx + 5)]);
        let ttl_buf: [u8; 4] = array(&working_buffer[(null_ptr_idx + 5)..(null_ptr_idx + 9)]);
        let rdl_buf: [u8; 2] = array(&working_buffer[(null_ptr_idx + 9)..(null_ptr_idx + 11)]);
        let rdata_buf = working_buffer[(null_ptr_idx + 11)..(null_ptr_idx + 15)].to_vec();
        let mut type_resource = match_type_resource(u16::from_be_bytes(type_resource_buf));
        let mut class_resource = match_class_resource(u16::from_be_bytes(class_resource_buf));
        if type_resource.is_none() {
            type_resource = Some(TypeResource::A);
        };
        if class_resource.is_none() {
            class_resource = Some(ClassResource::IN);
        };

        answers.push(Answer {
            name_buf: label_buf,
            type_resource: type_resource.unwrap(),
            class_resource: class_resource.unwrap(),
            ttl: u32::from_be_bytes(ttl_buf),
            rdlength: u16::from_be_bytes(rdl_buf),
            rdata_buf,
        });

        if current_answer != answer_count {
            Self::decode_and_build(
                current_answer + 1,
                starting_index + null_ptr_idx + 4 + 1,
                answer_count,
                answers,
                buf,
            )
        } else {
            answers
        }
    }
}
