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

    pub fn parse(&self) {
        // Header -- 12 bytes (96 bits)
        let header_items: Vec<u8> = self.buf.iter().map(|v| v.clone()).take(12).collect();

        let header = Header {
            identifier: u16::from_be_bytes(identifier),
        };
    }
}
