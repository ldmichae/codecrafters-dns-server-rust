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
        starting_index: usize,
        question_count: u16,
        mut questions: Vec<Question>,
        buf: &[u8],
    ) -> Vec<Question> {
        let working_buffer = buf[starting_index..].to_vec();
        let null_ptr_idx = working_buffer.iter().position(|v| *v == 0).unwrap();
        let mut label_buf: Vec<u8> = working_buffer[..(null_ptr_idx + 1)].to_vec();
        // println!("label_buf");
        // label_buf.iter().for_each(|v| println!("{:08b}", v));
        if let Some(compression_marker) = label_buf.iter().position(|v| *v == 0b11000000) {
            // println!("encountered compression pointer -> {}", compression_marker);
            let marked_octal_idx = label_buf[compression_marker + 1] as usize;
            // println!("marked_octal_idx -> {}", marked_octal_idx);
            // println!("searching for null ptr in base buffer...");
            let compression_ref_null_ptr_idx = buf[marked_octal_idx..]
                .iter()
                .position(|v| *v == 0)
                .unwrap();
            // println!("located null ptr at idx {}", compression_ref_null_ptr_idx);
            let decompressed_ptr_buf =
                buf[marked_octal_idx..(marked_octal_idx + compression_ref_null_ptr_idx)].to_vec();
            // println!("decomp_ptr_buf {:?}", decompressed_ptr_buf);
            let split_label_buf = (
                label_buf[..compression_marker].to_vec(),
                label_buf[compression_marker + 2..].to_vec(),
            );
            label_buf = [split_label_buf.0, decompressed_ptr_buf, split_label_buf.1].concat();
        }

        // name_buf.iter().for_each(|f| println!("{:08b}", f));
        // println!("================");
        let type_resource_buf: [u8; 2] =
            array(&working_buffer[(null_ptr_idx + 1)..(null_ptr_idx + 3)]);
        let class_resource_buf: [u8; 2] =
            array(&working_buffer[(null_ptr_idx + 3)..(null_ptr_idx + 5)]);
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
            name_buf: label_buf.clone(),
            type_resource: type_resource.unwrap(),
            class_resource: class_resource.unwrap(),
        });

        if current_question != question_count {
            println!("Multiple questions encountered -- proceeding");
            Self::decode_and_build(
                current_question + 1,
                starting_index + null_ptr_idx + 4 + 1,
                question_count,
                questions,
                buf,
            )
        } else {
            questions
        }
    }
}
