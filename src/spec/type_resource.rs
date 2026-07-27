#[derive(Debug, Clone, Copy)]
pub enum TypeResource {
    A = 1,
    NS = 2,
    MD = 3,
    MF = 4,
    CNAME = 5,
    SOA = 6,
    MB = 7,
    MG = 8,
    MR = 9,
    NULL = 10,
    WKS = 11,
    PTR = 12,
    HINFO = 13,
    MINFO = 14,
    MX = 15,
    TXT = 16,
}

pub fn match_type_resource(inp: u16) -> Option<TypeResource> {
    println!("(TR) received inp {:b}", inp);
    match inp {
        1 => Some(TypeResource::A),
        2 => Some(TypeResource::NS),
        3 => Some(TypeResource::MD),
        4 => Some(TypeResource::MF),
        5 => Some(TypeResource::CNAME),
        6 => Some(TypeResource::SOA),
        7 => Some(TypeResource::MB),
        8 => Some(TypeResource::MG),
        9 => Some(TypeResource::MR),
        10 => Some(TypeResource::NULL),
        11 => Some(TypeResource::WKS),
        12 => Some(TypeResource::PTR),
        13 => Some(TypeResource::HINFO),
        14 => Some(TypeResource::MINFO),
        15 => Some(TypeResource::MX),
        16 => Some(TypeResource::TXT),
        _ => None,
    }
}
