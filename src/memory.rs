pub struct Memory {
    bytes: Vec<u8>,
}

impl Memory {
    pub fn new(size: usize) -> Self {
        Memory {
            bytes: vec![0; size],
        }
    }

    pub fn len(&self) -> usize {
        self.bytes.len()
    }

    #[inline(always)]
    pub fn read_u8(&self, addr: u32) -> u8 {
        self.bytes[addr as usize]
    }
    pub fn read_u16(&self, addr: u32) -> u16 {
        let low = self.read_u8(addr);
        let high = self.read_u8(addr + 1);
        u16::from_le_bytes([low as u8, high as u8])
    }
    pub fn read_u32(&self, addr: u32) -> u32 {
        let b0 = self.read_u8(addr);
        let b1 = self.read_u8(addr + 1);
        let b2 = self.read_u8(addr + 2);
        let b3 = self.read_u8(addr + 3);
        u32::from_le_bytes([b0, b1, b2, b3])
    }

    #[inline(always)]
    pub fn write_u8(&mut self, addr: u32, value: u8) {
        self.bytes[addr as usize] = value;
    }
    pub fn write_u16(&mut self, addr: u32, value: u16) {
        let bytes = value.to_le_bytes();
        self.write_u8(addr, bytes[0]);
        self.write_u8(addr + 1, bytes[1]);
    }
    pub fn write_u32(&mut self, addr: u32, value: u32) {
        let bytes = value.to_le_bytes();
        self.write_u8(addr, bytes[0]);
        self.write_u8(addr + 1, bytes[1]);
        self.write_u8(addr + 2, bytes[2]);
        self.write_u8(addr + 3, bytes[3]);
    }
    pub fn write_bytes(&mut self, addr: u32, data: &[u8]) {
        for (i, &byte) in data.iter().enumerate() {
            self.write_u8(addr + i as u32, byte);
        }
    }
}

impl Default for Memory {
    fn default() -> Self {
        Self::new(1024 * 1024) // 1 MiB
    }
}
