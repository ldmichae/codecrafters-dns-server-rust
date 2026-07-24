use crate::spec::{class_resource::ClassResource, type_resource::TypeResource};

pub struct Question<'a> {
    pub name: &'a str,
    pub type_resource: TypeResource,
    pub class_resource: ClassResource,
}

impl Question<'_> {
    pub fn write_name(&mut self) {
        let mut buf: Vec<u8> = Vec::new();
        self.name.split(".").for_each(|item| {
            buf.push(item.len() as u8);
            buf.extend_from_slice(item.as_bytes());
        });
        println!("{:?}", buf);
    }
}
