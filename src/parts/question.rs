use crate::spec::{class_resource::ClassResource, type_resource::TypeResource};

#[derive(Debug, Clone)]
pub struct Question<'a> {
    pub name: &'a str,
    pub name_buf: Vec<u8>,
    pub type_resource: TypeResource,
    pub class_resource: ClassResource,
}

impl Question<'_> {
    pub fn build_name_buf(&mut self) {
        let mut buf: Vec<u8> = Vec::new();
        self.name.split(".").for_each(|item| {
            buf.push(item.len() as u8);
            buf.extend_from_slice(item.as_bytes());
        });
        buf.push(b'\0');

        self.name_buf = buf;
    }
}
