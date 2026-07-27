#[derive(Debug, Clone, Copy)]
pub enum ClassResource {
    IN = 1,
    CS = 2,
    CH = 3,
    HS = 4,
}

pub fn match_class_resource(inp: u16) -> Option<ClassResource> {
    println!("(CR) received inp {:b}", inp);
    match inp {
        1 => Some(ClassResource::IN),
        2 => Some(ClassResource::CS),
        3 => Some(ClassResource::CH),
        4 => Some(ClassResource::HS),
        _ => None,
    }
}
