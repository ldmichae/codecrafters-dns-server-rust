use std::collections::HashMap;

use crate::{
    packet::parser::array,
    spec::{
        class_resource::{ClassResource, match_class_resource},
        type_resource::{TypeResource, match_type_resource},
    },
};

#[derive(Debug, Clone)]
pub struct Question {
    pub name_buf: Vec<u8>,
    pub type_resource: TypeResource,
    pub class_resource: ClassResource,
}

pub fn build_name_buf(name: &str, with_null_ptr_end: bool) -> Vec<u8> {
    let mut buf: Vec<u8> = Vec::new();
    name.split(".").for_each(|item| {
        buf.push(item.len() as u8);
        buf.extend_from_slice(item.as_bytes());
    });

    if with_null_ptr_end {
        buf.push(b'\0')
    };

    buf
}

impl Question {
    pub fn new(name: String, type_resource: TypeResource, class_resource: ClassResource) -> Self {
        let name_buf = build_name_buf(&name, true);
        Question {
            type_resource,
            class_resource,
            name_buf,
        }
    }

    pub fn decode_and_build(
        current_question: u16,
        question_count: u16,
        octet_offset: u16,
        mut questions: Vec<Question>,
        buf: &[u8],
    ) -> Vec<Question> {
        let mut map: HashMap<u16, u8> = HashMap::new();
        let null_ptr_idx = buf.iter().position(|v| *v == 0).unwrap();
        let name_buf: Vec<u8> = buf[..(null_ptr_idx + 1)].to_vec();
        name_buf.iter().enumerate().for_each(|(i, v)| {
            map.entry(octet_offset + (i as u16)).or_insert(*v);
        });

        name_buf.iter().for_each(|f| println!("{:08b}", f));
        println!("================");
        let type_resource_buf: [u8; 2] = array(&buf[(null_ptr_idx + 1)..(null_ptr_idx + 3)]);
        let class_resource_buf: [u8; 2] = array(&buf[(null_ptr_idx + 3)..(null_ptr_idx + 5)]);
        let mut type_resource = match_type_resource(u16::from_be_bytes(type_resource_buf));
        let mut class_resource = match_class_resource(u16::from_be_bytes(class_resource_buf));
        if type_resource.is_none() {
            eprintln!("NO TYPE RESOURCE FOUND... USING DEFAULT");
            type_resource = Some(TypeResource::A);
        };
        if class_resource.is_none() {
            eprintln!("NO TYPE RESOURCE FOUND... USING DEFAULT");
            class_resource = Some(ClassResource::IN);
        };

        questions.push(Question {
            name_buf,
            type_resource: type_resource.unwrap(),
            class_resource: class_resource.unwrap(),
        });

        if current_question != question_count {
            Self::decode_and_build(
                current_question + 1,
                question_count,
                octet_offset + map.keys().len() as u16 + 4,
                questions,
                &buf[(null_ptr_idx + 4)..],
            )
        } else {
            questions
        }
    }
}
