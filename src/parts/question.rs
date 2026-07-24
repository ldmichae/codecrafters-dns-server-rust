use crate::spec::{class_resource::ClassResource, type_resource::TypeResource};

#[derive(Debug, Clone)]
pub struct Question {
    pub name: String,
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
            name,
            type_resource,
            class_resource,
            name_buf,
        }
    }
}
