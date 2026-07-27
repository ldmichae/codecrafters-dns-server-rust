use crate::parts::header::Header;

pub struct Parser {
    pub buf: Vec<u8>,
    position: usize,
}

pub fn array<T: Copy, const N: usize>(slice: &[T]) -> [T; N] {
    slice
        .try_into()
        .expect("slice should have the length of the array")
}

impl Parser {
    pub fn new(buf: Vec<u8>) -> Self {
        Parser { buf, position: 0 }
    }

    pub fn advance_ptr(&mut self) {
        if self.buf.len() == self.position {
            panic!("Attempted to advance while already at bound.")
        }
        self.position += 1
    }

    pub fn parse(&self) -> Header {
        // Header -- 12 bytes (96 bits)
        let header_items: [u8; 12] = array(&self.buf[..12]);
        let mut header = Header::new();
        Header::decode_and_build(&mut header, header_items);
        let others: [u8; 54] = array(&self.buf[11..55]);
        others.iter().for_each(|i| println!("{:b}", i));
        header
    }
}
