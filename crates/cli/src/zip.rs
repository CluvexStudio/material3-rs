use std::io::{Result, Write};

const PAGE: usize = 16 * 1024;

pub struct Archive {
    out: Vec<u8>,
    directory: Vec<u8>,
    count: u16,
}

impl Archive {
    pub fn new() -> Self {
        Self { out: Vec::new(), directory: Vec::new(), count: 0 }
    }

    pub fn add(&mut self, name: &str, data: &[u8]) {
        let alignment = if name.ends_with(".so") { PAGE } else { 4 };
        let offset = self.out.len();
        let unpadded = offset + 30 + name.len();
        let padding = unpadded.next_multiple_of(alignment) - unpadded;

        let mut common = Vec::new();
        for value in [10_u16, 0x800, 0, 0, 0x21] {
            common.extend(value.to_le_bytes());
        }
        let size = u32::try_from(data.len()).expect("files in a package are below 4 GB");
        for value in [checksum(data), size, size] {
            common.extend(value.to_le_bytes());
        }
        common.extend((name.len() as u16).to_le_bytes());

        self.out.extend(b"PK\x03\x04");
        self.out.extend(&common);
        self.out.extend((padding as u16).to_le_bytes());
        self.out.extend(name.as_bytes());
        self.out.resize(self.out.len() + padding, 0);
        self.out.extend(data);

        self.directory.extend(b"PK\x01\x02");
        self.directory.extend(10_u16.to_le_bytes());
        self.directory.extend(&common);
        self.directory.extend([0; 12]);
        self.directory.extend((offset as u32).to_le_bytes());
        self.directory.extend(name.as_bytes());
        self.count += 1;
    }

    pub fn write(self, mut to: impl Write) -> Result<()> {
        to.write_all(&self.out)?;
        to.write_all(&self.directory)?;
        to.write_all(b"PK\x05\x06\0\0\0\0")?;
        to.write_all(&self.count.to_le_bytes())?;
        to.write_all(&self.count.to_le_bytes())?;
        to.write_all(&(self.directory.len() as u32).to_le_bytes())?;
        to.write_all(&(self.out.len() as u32).to_le_bytes())?;
        to.write_all(&[0, 0])
    }
}

fn checksum(data: &[u8]) -> u32 {
    const TABLE: [u32; 256] = {
        let mut table = [0; 256];
        let mut i = 0;
        while i < 256 {
            let (mut value, mut bit) = (i as u32, 0);
            while bit < 8 {
                value = (value >> 1) ^ if value & 1 == 1 { 0xedb8_8320 } else { 0 };
                bit += 1;
            }
            table[i] = value;
            i += 1;
        }
        table
    };
    !data
        .iter()
        .fold(!0, |crc, byte| (crc >> 8) ^ TABLE[((crc ^ u32::from(*byte)) & 0xff) as usize])
}
