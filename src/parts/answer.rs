use crate::{
    parts::question::build_name_buf,
    spec::{class_resource::ClassResource, type_resource::TypeResource},
};

pub struct Answer {
    pub name: String,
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
        name: String,
        type_resource: TypeResource,
        class_resource: ClassResource,
        ttl: usize,
        rdata: String,
    ) -> Self {
        let name_buf = build_name_buf(&name, true);
        let rdata_buf = build_name_buf(&rdata, false);
        println!("RDATA_BUF {:?}... len {:?}", rdata_buf, rdata_buf.len());
        Answer {
            name,
            name_buf,
            type_resource,
            class_resource,
            ttl: ttl.try_into().expect("TTL OVERFLOW"),
            rdlength: (rdata_buf.len() / 2).try_into().expect("RDLENGTH OVERFLOW"),
            rdata,
            rdata_buf,
        }
    }
}
