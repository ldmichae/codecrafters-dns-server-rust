use crate::{
    parts::question::build_name_buf,
    spec::{class_resource::ClassResource, type_resource::TypeResource},
};

pub struct Answer {
    pub name_buf: Vec<u8>,
    pub type_resource: TypeResource,
    pub class_resource: ClassResource,
    pub ttl: u32,
    pub rdlength: u16,
    pub rdata: String,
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
            rdata,
            rdata_buf,
        }
    }
}
