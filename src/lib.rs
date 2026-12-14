#[derive(Debug, PartialEq)]
pub enum HeaderSize {
    Inline(usize),
    NextWord,
}

#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Header([u8; 8]);
impl Header {
    pub fn new(proto: [u8; 4]) -> Self {
        let mut bytes = [0u8; 8];
        bytes[..4].copy_from_slice(&proto);
        Header(bytes)
    }

    pub fn with_x(mut self, x: u8) -> Self {
        self.0[4] = x;
        self
    }

    pub fn with_y(mut self, y: u8) -> Self {
        self.0[5] = y;
        self
    }

    pub fn with_xy(mut self, xy: u16) -> Self {
        self.0[4] = (xy >> 8) as u8;
        self.0[5] = xy as u8;
        self
    }

    pub fn with_size(mut self, size: usize) -> (Header, Option<[u8; 8]>) {
        let sz = size.min(0xfffe);
        let extra = if sz == size {
            self.0[6] = (sz >> 8) as u8;
            self.0[7] = sz as u8;
            None
        } else {
            self.0[6] = 0xff;
            self.0[7] = 0xff;
            Some((size as u64).to_be_bytes())
        };
        (self, extra)
    }

    pub fn proto(self) -> [u8; 4] {
        let mut proto = [0u8; 4];
        proto.copy_from_slice(&self.0[..4]);
        proto
    }

    pub fn proto_u32(self) -> u32 {
        u32::from_be_bytes(self.proto())
    }

    pub fn proto_str(&self) -> Option<&str> {
        std::str::from_utf8(&self.0[..4]).ok()
    }

    pub fn x(&self) -> u8 {
        self.0[4]
    }

    pub fn y(&self) -> u8 {
        self.0[5]
    }

    pub fn xy(&self) -> u16 {
        ((self.x() as u16) << 8) | self.y() as u16
    }

    pub fn size(&self) -> HeaderSize {
        let mut sb = [0u8; 4];
        sb[2..].copy_from_slice(&self.0[6..]);
        let sz = u32::from_be_bytes(sb) as usize;
        if sz == 0xffff {
            HeaderSize::NextWord
        } else {
            HeaderSize::Inline(sz)
        }
    }

    pub fn as_bytes(&self) -> &[u8; 8] {
        &self.0
    }
}

impl std::fmt::Display for Header {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let proto = self.proto_u32();
        write!(f, "proto: {proto:#010x} ({proto})")?;
        if let Some(s) = self.proto_str() {
            write!(f, " ('{s}')")?;
        }
        write!(f, " x: {:#4x}", self.x())?;
        write!(f, " y: {:#4x}", self.y())?;
        match self.size() {
            HeaderSize::Inline(sz) => write!(f, " size: {sz}")?,
            HeaderSize::NextWord => write!(f, " (wide)")?,
        }
        Ok(())
    }
}

impl From<[u8; 8]> for Header {
    fn from(b: [u8; 8]) -> Header {
        Header(b)
    }
}

impl From<&[u8; 8]> for Header {
    fn from(b: &[u8; 8]) -> Header {
        Header(*b)
    }
}

impl From<Header> for [u8; 8] {
    fn from(hdr: Header) -> [u8; 8] {
        hdr.0
    }
}

impl From<u64> for Header {
    fn from(n: u64) -> Header {
        Header::from(n.to_be_bytes())
    }
}

impl From<Header> for u64 {
    fn from(hdr: Header) -> u64 {
        u64::from_be_bytes(hdr.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn header() {
        let hdr = Header::from(b".fr8\x42\x01\0\x08");
        assert_eq!(Some(".fr8"), hdr.proto_str());
        assert_eq!(0x2e667238, hdr.proto_u32());
        assert_eq!(0x42, hdr.x());
        assert_eq!(1, hdr.y());
        assert_eq!(HeaderSize::Inline(8), hdr.size());
    }

    #[test]
    fn header_wide() {
        let hdr = Header::from(b"abcd\x53\x11\xff\xff");
        assert_eq!(Some("abcd"), hdr.proto_str());
        assert_eq!(0x61626364, hdr.proto_u32());
        assert_eq!(0x53, hdr.x());
        assert_eq!(17, hdr.y());
        assert_eq!(HeaderSize::NextWord, hdr.size());
    }

    #[test]
    fn u64_round_trip() {
        let n = 0x626f726b99123456u64;
        let hdr = Header::from(n);
        assert_eq!(Some("bork"), hdr.proto_str());
        assert_eq!(0x626f726b, hdr.proto_u32());
        assert_eq!(0x99, hdr.x());
        assert_eq!(18, hdr.y());
        assert_eq!(HeaderSize::Inline(0x3456), hdr.size());

        assert_eq!(n, u64::from(hdr));
    }

    #[test]
    fn new_round_trip() {
        let (hdr, extra) = Header::new(*b"bork").with_x(22).with_y(3).with_size(350);
        assert_eq!(None, extra);
        assert_eq!(Some("bork"), hdr.proto_str());
        assert_eq!(0x626f726b, hdr.proto_u32());
        assert_eq!(22, hdr.x());
        assert_eq!(3, hdr.y());
        assert_eq!(HeaderSize::Inline(350), hdr.size());

        assert_eq!(0x626f726b1603015e, u64::from(hdr));
    }

    #[test]
    fn new_round_trip_wide() {
        let (hdr, extra) = Header::new(*b"bork")
            .with_x(22)
            .with_y(188)
            .with_size(0x12345678);
        assert_eq!(Some([0, 0, 0, 0, 0x12, 0x34, 0x56, 0x78]), extra);
        assert_eq!(Some("bork"), hdr.proto_str());
        assert_eq!(0x626f726b, hdr.proto_u32());
        assert_eq!(22, hdr.x());
        assert_eq!(188, hdr.y());
        assert_eq!(HeaderSize::NextWord, hdr.size());

        assert_eq!(0x626f726b16bcffff, u64::from(hdr));
    }

    #[test]
    fn bytes_round_trip() {
        let bytes = [0x62, 0x6f, 0x72, 0x6b, 0x99, 0x12, 0x34, 0x56];
        let hdr = Header::from(bytes);
        assert_eq!(Some("bork"), hdr.proto_str());
        assert_eq!(0x626f726b, hdr.proto_u32());
        assert_eq!(0x99, hdr.x());
        assert_eq!(18, hdr.y());
        assert_eq!(HeaderSize::Inline(0x3456), hdr.size());

        assert_eq!(bytes, <[u8; 8]>::from(hdr));
    }
}
