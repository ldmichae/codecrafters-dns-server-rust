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

    pub fn decode_and_build(buf: &[u8]) -> Question {
        let null_ptr_idx = buf.iter().position(|v| *v == 0).unwrap();
        let name_buf: Vec<u8> = buf[..null_ptr_idx].to_vec();
        let type_resource_buf: [u8; 2] = array(&buf[null_ptr_idx..(null_ptr_idx + 2)]);
        let class_resource_buf: [u8; 2] = array(&buf[(null_ptr_idx + 2)..(null_ptr_idx + 4)]);
        println!("TR BUF {:?}", type_resource_buf);
        println!("CR BUF {:?}", class_resource_buf);
        let type_resource = match_type_resource(u16::from_be_bytes(type_resource_buf));
        let class_resource = match_class_resource(u16::from_be_bytes(class_resource_buf));
        if type_resource.is_none() {
            panic!("NO TYPE RESOURCE FOUND!")
        };
        if class_resource.is_none() {
            panic!("NO TYPE RESOURCE FOUND!")
        };

        Question {
            name_buf,
            type_resource: type_resource.unwrap(),
            class_resource: class_resource.unwrap(),
        }
    }
}
