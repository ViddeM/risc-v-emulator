use eyre::Context;

use crate::{
    instruction::{
        BaseIntegerInstructions, ImmDecoder, Instruction, RdDecoder, Rs1Decoder, Rs2Decoder,
    },
    memory::Memory,
};

pub struct Cpu {
    regs: [u32; 32],
    pc: u32,
    running: bool,
}

impl Cpu {
    pub fn new() -> Self {
        Cpu {
            regs: [0; 32],
            pc: 0,
            running: true,
        }
    }

    pub fn start(&mut self, memory: &mut Memory) -> eyre::Result<()> {
        println!("Starting CPU");
        self.running = true;
        while self.running {
            self.log_cpu_state();
            let curr_pc = self.pc;
            let instruction = Instruction::decode(memory.read_u32(curr_pc))
                .wrap_err("Failed to decode instruction")?;

            self.pc = curr_pc.wrapping_add(4);

            match instruction {
                Instruction::BaseInteger(base_integer_instructions) => {
                    self.execute_base_instruction(memory, base_integer_instructions)
                }
            }
        }

        Ok(())
    }

    fn log_cpu_state(&self) {
        println!("=== CPU State ===");
        println!("PC: {:#010x}", self.pc);
        println!(
            "x0  (zero) = {:#010x}    x16 (a6  ) = {:#010x}",
            self.regs[0], self.regs[16]
        );
        println!(
            "x1  (ra  ) = {:#010x}    x17 (a7  ) = {:#010x}",
            self.regs[1], self.regs[17]
        );
        println!(
            "x2  (sp  ) = {:#010x}    x18 (s2  ) = {:#010x}",
            self.regs[2], self.regs[18]
        );
        println!(
            "x3  (gp  ) = {:#010x}    x19 (s3  ) = {:#010x}",
            self.regs[3], self.regs[19]
        );
        println!(
            "x4  (tp  ) = {:#010x}    x20 (s4  ) = {:#010x}",
            self.regs[4], self.regs[20]
        );
        println!(
            "x5  (t0  ) = {:#010x}    x21 (s5  ) = {:#010x}",
            self.regs[5], self.regs[21]
        );
        println!(
            "x6  (t1  ) = {:#010x}    x22 (s6  ) = {:#010x}",
            self.regs[6], self.regs[22]
        );
        println!(
            "x7  (t2  ) = {:#010x}    x23 (s7  ) = {:#010x}",
            self.regs[7], self.regs[23]
        );
        println!(
            "x8  (s0  ) = {:#010x}    x24 (s8  ) = {:#010x}",
            self.regs[8], self.regs[24]
        );
        println!(
            "x9  (s1  ) = {:#010x}    x25 (s9  ) = {:#010x}",
            self.regs[9], self.regs[25]
        );
        println!(
            "x10 (a0  ) = {:#010x}    x26 (s10 ) = {:#010x}",
            self.regs[10], self.regs[26]
        );
        println!(
            "x11 (a1  ) = {:#010x}    x27 (s11 ) = {:#010x}",
            self.regs[11], self.regs[27]
        );
        println!(
            "x12 (a2  ) = {:#010x}    x28 (t3  ) = {:#010x}",
            self.regs[12], self.regs[28]
        );
        println!(
            "x13 (a3  ) = {:#010x}    x29 (t4  ) = {:#010x}",
            self.regs[13], self.regs[29]
        );
        println!(
            "x14 (a4  ) = {:#010x}    x30 (t5  ) = {:#010x}",
            self.regs[14], self.regs[30]
        );
        println!(
            "x15 (a5  ) = {:#010x}    x31 (t6  ) = {:#010x}",
            self.regs[15], self.regs[31]
        );

        println!("\n\n");
    }

    fn execute_base_instruction(
        &mut self,
        memory: &mut Memory,
        instruction: BaseIntegerInstructions,
    ) {
        match instruction {
            BaseIntegerInstructions::Add(r) => {
                self.regs[r.rd()] = self.regs[r.rs1()].wrapping_add(self.regs[r.rs2()]);
            }
            BaseIntegerInstructions::Sub(r) => {
                self.regs[r.rd()] = self.regs[r.rs1()].wrapping_sub(self.regs[r.rs2()]);
            }
            BaseIntegerInstructions::Xor(r) => {
                self.regs[r.rd()] = self.regs[r.rs1()] ^ self.regs[r.rs2()];
            }
            BaseIntegerInstructions::Or(r) => {
                self.regs[r.rd()] = self.regs[r.rs1()] | self.regs[r.rs2()];
            }
            BaseIntegerInstructions::And(r) => {
                self.regs[r.rd()] = self.regs[r.rs1()] & self.regs[r.rs2()];
            }
            BaseIntegerInstructions::Sll(r) => {
                self.regs[r.rd()] = self.regs[r.rs1()].wrapping_shl(self.regs[r.rs2()] & 0x1f);
            }
            BaseIntegerInstructions::Srl(r) => {
                self.regs[r.rd()] = self.regs[r.rs1()].wrapping_shr(self.regs[r.rs2()] & 0x1f);
            }
            BaseIntegerInstructions::Sra(r) => {
                self.regs[r.rd()] =
                    ((self.regs[r.rs1()] as i32).wrapping_shr(self.regs[r.rs2()] & 0x1f)) as u32;
            }
            BaseIntegerInstructions::Slt(r) => {
                self.regs[r.rd()] =
                    ((self.regs[r.rs1()] as i32) < (self.regs[r.rs2()] as i32)) as u32;
            }
            BaseIntegerInstructions::Sltu(r) => {
                self.regs[r.rd()] = (self.regs[r.rs1()] < self.regs[r.rs2()]) as u32;
            }
            BaseIntegerInstructions::Addi(i) => {
                self.regs[i.rd()] = self.regs[i.rs1()].wrapping_add(i.imm() as u32);
            }
            BaseIntegerInstructions::Xori(i) => {
                self.regs[i.rd()] = self.regs[i.rs1()] ^ (i.imm() as u32);
            }
            BaseIntegerInstructions::Ori(i) => {
                self.regs[i.rd()] = self.regs[i.rs1()] | (i.imm() as u32);
            }
            BaseIntegerInstructions::Andi(i) => {
                self.regs[i.rd()] = self.regs[i.rs1()] & (i.imm() as u32);
            }
            BaseIntegerInstructions::Slli(i) => {
                self.regs[i.rd()] = self.regs[i.rs1()].wrapping_shl((i.imm() & 0x1f) as u32);
            }
            BaseIntegerInstructions::Srli(i) => {
                self.regs[i.rd()] = self.regs[i.rs1()].wrapping_shr((i.imm() & 0x1f) as u32);
            }
            BaseIntegerInstructions::Srai(i) => {
                self.regs[i.rd()] =
                    ((self.regs[i.rs1()] as i32).wrapping_shr((i.imm() & 0x1f) as u32)) as u32;
            }
            BaseIntegerInstructions::Slti(i) => {
                self.regs[i.rd()] = ((self.regs[i.rs1()] as i32) < (i.imm() as i32)) as u32;
            }
            BaseIntegerInstructions::Sltiu(i) => {
                self.regs[i.rd()] = (self.regs[i.rs1()] < (i.imm() as u32)) as u32;
            }
            BaseIntegerInstructions::Lb(i) => {
                let addr = (i.rs1().wrapping_add(i.imm())) as u32;
                self.regs[i.rd()] = memory.read_u8(addr) as i8 as i32 as u32;
            }
            BaseIntegerInstructions::Lh(i) => {
                let addr = (i.rs1().wrapping_add(i.imm())) as u32;
                self.regs[i.rd()] = memory.read_u16(addr) as i16 as i32 as u32;
            }
            BaseIntegerInstructions::Lw(i) => {
                let addr = (i.rs1().wrapping_add(i.imm())) as u32;
                self.regs[i.rd()] = memory.read_u32(addr);
            }
            BaseIntegerInstructions::Lbu(i) => {
                let addr = (i.rs1().wrapping_add(i.imm())) as u32;
                self.regs[i.rd()] = memory.read_u8(addr) as u32;
            }
            BaseIntegerInstructions::Lhu(i) => {
                let addr = (i.rs1().wrapping_add(i.imm())) as u32;
                self.regs[i.rd()] = memory.read_u16(addr) as u32;
            }
            BaseIntegerInstructions::Sb(s) => {
                let addr = (s.rs1().wrapping_add(s.imm())) as u32;
                memory.write_u8(addr, (self.regs[s.rs2()] & 0xff) as u8);
            }
            BaseIntegerInstructions::Sh(s) => {
                let addr = (s.rs1().wrapping_add(s.imm())) as u32;
                memory.write_u16(addr, (self.regs[s.rs2()] & 0xffff) as u16);
            }
            BaseIntegerInstructions::Sw(s) => {
                let addr = (s.rs1().wrapping_add(s.imm())) as u32;
                memory.write_u32(addr, self.regs[s.rs2()]);
            }
            BaseIntegerInstructions::Beq(b) => {
                if self.regs[b.rs1()] == self.regs[b.rs2()] {
                    self.pc = self.pc.wrapping_add(b.imm() as u32);
                }
            }
            BaseIntegerInstructions::Bne(b) => {
                if self.regs[b.rs1()] != self.regs[b.rs2()] {
                    self.pc = self.pc.wrapping_add(b.imm() as u32);
                }
            }
            BaseIntegerInstructions::Blt(b) => {
                if (self.regs[b.rs1()] as i32) < (self.regs[b.rs2()] as i32) {
                    self.pc = self.pc.wrapping_add(b.imm() as u32);
                }
            }
            BaseIntegerInstructions::Bge(b) => {
                if (self.regs[b.rs1()] as i32) >= (self.regs[b.rs2()] as i32) {
                    self.pc = self.pc.wrapping_add(b.imm() as u32);
                }
            }
            BaseIntegerInstructions::Bltu(b) => {
                if self.regs[b.rs1()] < self.regs[b.rs2()] {
                    self.pc = self.pc.wrapping_add(b.imm() as u32);
                }
            }
            BaseIntegerInstructions::Bgeu(b) => {
                if self.regs[b.rs1()] >= self.regs[b.rs2()] {
                    self.pc = self.pc.wrapping_add(b.imm() as u32);
                }
            }
            BaseIntegerInstructions::Jal(j) => {
                let link = self.pc;
                self.regs[j.rd()] = link;
                self.pc = self.pc.wrapping_add(j.imm() as u32);
            }
            BaseIntegerInstructions::Jalr(i) => {
                let link = self.pc;
                let target = self.regs[i.rs1()].wrapping_add(i.imm() as u32) & !1;
                self.regs[i.rd()] = link;
                self.pc = target;
            }
            BaseIntegerInstructions::Lui(u) => {
                self.regs[u.rd()] = u.imm() as u32;
            }
            BaseIntegerInstructions::Auipc(u) => {
                self.regs[u.rd()] = self.pc.wrapping_add(u.imm() as u32);
            }
            BaseIntegerInstructions::Ecall(_) => {
                println!("ECALL - halting");
                self.running = false;
            }
            BaseIntegerInstructions::Ebreak(_) => {
                println!("EBREAK");
            }
        }
    }
}

impl Default for Cpu {
    fn default() -> Self {
        Self::new()
    }
}
