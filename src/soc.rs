use std::path::Path;

use eyre::Context;

use crate::{cpu::Cpu, memory::Memory};

#[derive(Default)]
pub struct Soc {
    cpu: Cpu,
    memory: Memory,
}

impl Soc {
    pub fn new() -> Self {
        Soc {
            cpu: Cpu::default(),
            memory: Memory::default(), // 1 MiB
        }
    }

    pub fn start(&mut self) -> eyre::Result<()> {
        self.cpu.start(&mut self.memory)
    }

    pub fn load_file<P: AsRef<Path>>(&mut self, path: P) -> eyre::Result<()> {
        let data = std::fs::read(path).wrap_err("Failed to read file")?;
        self.memory.write_bytes(0, &data);
        Ok(())
    }
}
