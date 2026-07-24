use crate::spec::{class_resource::ClassResource, type_resource::TypeResource};

pub struct Question<'a> {
    name: &'a [u8],
    type_resource: TypeResource,
    class_resource: ClassResource,
}

impl Question<'_> {
    pub fn write_name(&mut self, name: String) {
        let parts = name.split('.');
        parts.for_each(|p| {
            let part_len = p.len();
            let b: u16 = part_len.try_into().unwrap();
        });
    }
}
