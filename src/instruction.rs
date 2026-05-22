pub enum Instruction {
    BaseInteger(BaseIntegerInstructions),
}

pub enum BaseIntegerInstructions {
    Add(R),
    Sub(R),
    Xor(R),
    Or(R),
    And(R),
    Sll(R),
    Srl(R),
    Sra(R),
    Slt(R),
    Sltu(R),
    Addi(I),
    Xori(I),
    Ori(I),
    Andi(I),
    Slli(I),
    Srli(I),
    Srai(I),
    Slti(I),
    Sltiu(I),
    Lb(I),
    Lh(I),
    Lw(I),
    Lbu(I),
    Lhu(I),
    Sb(S),
    Sh(S),
    Sw(S),
    Beq(B),
    Bne(B),
    Blt(B),
    Bge(B),
    Bltu(B),
    Bgeu(B),
    Jalr(I),
    Jal(J),
    Lui(U),
    Auipc(U),
    Ecall(I),
    Ebreak(I),
}

impl From<BaseIntegerInstructions> for Instruction {
    fn from(value: BaseIntegerInstructions) -> Self {
        Instruction::BaseInteger(value)
    }
}

impl Instruction {
    fn decode_op(r: R) -> eyre::Result<Self> {
        let res = match (r.funct3(), r.funct7()) {
            (0x0, 0x0) => BaseIntegerInstructions::Add(r).into(),
            (0x0, 0x20) => BaseIntegerInstructions::Sub(r).into(),
            (0x4, 0x0) => BaseIntegerInstructions::Xor(r).into(),
            (0x6, 0x0) => BaseIntegerInstructions::Or(r).into(),
            (0x7, 0x0) => BaseIntegerInstructions::And(r).into(),
            (0x1, 0x0) => BaseIntegerInstructions::Sll(r).into(),
            (0x5, 0x0) => BaseIntegerInstructions::Srl(r).into(),
            (0x5, 0x20) => BaseIntegerInstructions::Sra(r).into(),
            (0x2, 0x0) => BaseIntegerInstructions::Slt(r).into(),
            (0x3, 0x0) => BaseIntegerInstructions::Sltu(r).into(),
            (funct3, funct7) => eyre::bail!(
                "Unknown operation type instruction with funct3={funct3:#x} and funct7={funct7:#x}"
            ),
        };

        Ok(res)
    }

    fn decode_op_imm(i: I) -> eyre::Result<Self> {
        let res = match i.funct3() {
            0x0 => BaseIntegerInstructions::Addi(i).into(),
            0x4 => BaseIntegerInstructions::Xori(i).into(),
            0x6 => BaseIntegerInstructions::Ori(i).into(),
            0x7 => BaseIntegerInstructions::Andi(i).into(),
            0x1 => BaseIntegerInstructions::Slli(i).into(),
            0x5 => match i.imm() >> 10 {
                0x00 => BaseIntegerInstructions::Srli(i).into(),
                0x10 => BaseIntegerInstructions::Srai(i).into(),
                imm => eyre::bail!("Unknown shift immediate instruction with imm[11:0]={imm:#x}"),
            },
            0x2 => BaseIntegerInstructions::Slti(i).into(),
            0x3 => BaseIntegerInstructions::Sltiu(i).into(),
            funct3 => {
                eyre::bail!("Unknown immediate operation instruction with funct3={funct3:#x}")
            }
        };

        Ok(res)
    }

    fn decode_load(i: I) -> eyre::Result<Self> {
        let res = match i.funct3() {
            0x0 => BaseIntegerInstructions::Lb(i).into(),
            0x1 => BaseIntegerInstructions::Lh(i).into(),
            0x2 => BaseIntegerInstructions::Lw(i).into(),
            0x4 => BaseIntegerInstructions::Lbu(i).into(),
            0x5 => BaseIntegerInstructions::Lhu(i).into(),
            funct3 => eyre::bail!("Unknown load instruction with funct3={funct3:#x}"),
        };

        Ok(res)
    }

    fn decode_store(s: S) -> eyre::Result<Self> {
        let res = match s.funct3() {
            0x0 => BaseIntegerInstructions::Sb(s).into(),
            0x1 => BaseIntegerInstructions::Sh(s).into(),
            0x2 => BaseIntegerInstructions::Sw(s).into(),
            funct3 => eyre::bail!("Unknown store instruction with funct3={funct3:#x}"),
        };

        Ok(res)
    }

    fn decode_branch(b: B) -> eyre::Result<Self> {
        let res = match b.funct3() {
            0x0 => BaseIntegerInstructions::Beq(b).into(),
            0x1 => BaseIntegerInstructions::Bne(b).into(),
            0x4 => BaseIntegerInstructions::Blt(b).into(),
            0x5 => BaseIntegerInstructions::Bge(b).into(),
            0x6 => BaseIntegerInstructions::Bltu(b).into(),
            0x7 => BaseIntegerInstructions::Bgeu(b).into(),
            funct3 => eyre::bail!("Unknown branch instruction with funct3={funct3:#x}"),
        };

        Ok(res)
    }

    fn decode_jal(j: J) -> eyre::Result<Self> {
        Ok(BaseIntegerInstructions::Jal(j).into())
    }

    fn decode_jalr(i: I) -> eyre::Result<Self> {
        if i.funct3() != 0x0 {
            eyre::bail!("Unknown JALR instruction with funct3={:#x}", i.funct3());
        }

        Ok(BaseIntegerInstructions::Jalr(i).into())
    }

    fn decode_lui(u: U) -> eyre::Result<Self> {
        Ok(BaseIntegerInstructions::Lui(u).into())
    }

    fn decode_auipc(u: U) -> eyre::Result<Self> {
        Ok(BaseIntegerInstructions::Auipc(u).into())
    }

    fn decode_system(i: I) -> eyre::Result<Self> {
        let res = match i.imm() {
            0x000 => BaseIntegerInstructions::Ecall(i).into(),
            0x001 => BaseIntegerInstructions::Ebreak(i).into(),
            imm => eyre::bail!("Unknown system instruction with imm[11:0]={imm:#x}"),
        };

        Ok(res)
    }
}

impl Instruction {
    const OP: u32 = 0b0110011;
    const OP_IMM: u32 = 0b0010011;
    const LOAD: u32 = 0b0000011;
    const STORE: u32 = 0b0100011;
    const BRANCH: u32 = 0b1100011;
    const JALR: u32 = 0b1100111;
    const JAL: u32 = 0b1101111;
    const LUI: u32 = 0b0110111;
    const AUIPC: u32 = 0b0010111;
    const SYSTEM: u32 = 0b1110011;

    pub fn decode(raw: u32) -> eyre::Result<Self> {
        let opcode = raw & 0x7f;

        match opcode {
            Self::OP => Instruction::decode_op(R(raw)),
            Self::OP_IMM => Instruction::decode_op_imm(I(raw)),
            Self::LOAD => Instruction::decode_load(I(raw)),
            Self::STORE => Instruction::decode_store(S(raw)),
            Self::BRANCH => Instruction::decode_branch(B(raw)),
            Self::JALR => Instruction::decode_jalr(I(raw)),
            Self::JAL => Instruction::decode_jal(J(raw)),
            Self::LUI => Instruction::decode_lui(U(raw)),
            Self::AUIPC => Instruction::decode_auipc(U(raw)),
            Self::SYSTEM => Instruction::decode_system(I(raw)),
            opcode => eyre::bail!("Unknown opcode: {opcode:#x}"),
        }
    }
}

trait FmtDecoder {
    fn inner(&self) -> u32;

    #[inline(always)]
    fn opcode(&self) -> u32 {
        self.inner() & 0x7f
    }
}

pub trait RdDecoder: Sized + FmtDecoder {
    #[inline(always)]
    fn rd(&self) -> usize {
        ((self.inner() >> 7) & 0x1f) as usize
    }
}

pub trait Funct3Decoder: Sized + FmtDecoder {
    #[inline(always)]
    fn funct3(&self) -> u32 {
        (self.inner() >> 12) & 0x7
    }
}

pub trait Rs1Decoder: Sized + FmtDecoder {
    #[inline(always)]
    fn rs1(&self) -> usize {
        ((self.inner() >> 15) & 0x1f) as usize
    }
}

pub trait Rs2Decoder: Sized + FmtDecoder {
    #[inline(always)]
    fn rs2(&self) -> usize {
        ((self.inner() >> 20) & 0x1f) as usize
    }
}

pub trait Funct7Decoder: Sized + FmtDecoder {
    #[inline(always)]
    fn funct7(&self) -> u32 {
        self.inner() >> 25
    }
}

pub trait ImmDecoder: Sized + FmtDecoder {
    fn imm(&self) -> usize;
}

pub struct R(u32);

impl FmtDecoder for R {
    #[inline(always)]
    fn inner(&self) -> u32 {
        self.0
    }
}

impl RdDecoder for R {}
impl Funct3Decoder for R {}
impl Rs1Decoder for R {}
impl Rs2Decoder for R {}
impl Funct7Decoder for R {}

pub struct I(u32);

impl FmtDecoder for I {
    #[inline(always)]
    fn inner(&self) -> u32 {
        self.0
    }
}

impl RdDecoder for I {}
impl Funct3Decoder for I {}
impl Rs1Decoder for I {}
impl ImmDecoder for I {
    #[inline(always)]
    fn imm(&self) -> usize {
        (self.inner() >> 20) as usize
    }
}

pub struct S(u32);

impl FmtDecoder for S {
    #[inline(always)]
    fn inner(&self) -> u32 {
        self.0
    }
}

impl Funct3Decoder for S {}
impl Rs1Decoder for S {}
impl Rs2Decoder for S {}
impl ImmDecoder for S {
    #[inline(always)]
    fn imm(&self) -> usize {
        let imm11_5 = self.inner() >> 25;
        let imm4_0 = (self.inner() >> 7) & 0x1f;
        ((imm11_5 << 5) | imm4_0) as usize
    }
}

pub struct B(u32);

impl FmtDecoder for B {
    #[inline(always)]
    fn inner(&self) -> u32 {
        self.0
    }
}

impl Funct3Decoder for B {}
impl Rs1Decoder for B {}
impl Rs2Decoder for B {}
impl ImmDecoder for B {
    #[inline(always)]
    fn imm(&self) -> usize {
        let imm12 = (self.inner() >> 31) & 0x1;
        let imm10_5 = (self.inner() >> 25) & 0x3f;
        let imm4_1 = (self.inner() >> 8) & 0xf;
        let imm11 = (self.inner() >> 7) & 0x1;
        ((imm12 << 12) | (imm11 << 11) | (imm10_5 << 5) | (imm4_1 << 1)) as usize
    }
}

pub struct U(u32);

impl FmtDecoder for U {
    #[inline(always)]
    fn inner(&self) -> u32 {
        self.0
    }
}

impl RdDecoder for U {}
impl ImmDecoder for U {
    #[inline(always)]
    fn imm(&self) -> usize {
        (self.inner() & 0xfffff000) as usize
    }
}

pub struct J(u32);

impl FmtDecoder for J {
    #[inline(always)]
    fn inner(&self) -> u32 {
        self.0
    }
}

impl RdDecoder for J {}
impl ImmDecoder for J {
    #[inline(always)]
    fn imm(&self) -> usize {
        let imm20 = (self.inner() >> 31) & 0x1;
        let imm10_1 = (self.inner() >> 21) & 0x3ff;
        let imm11 = (self.inner() >> 20) & 0x1;
        let imm19_12 = (self.inner() >> 12) & 0xff;
        ((imm20 << 20) | (imm19_12 << 12) | (imm11 << 11) | (imm10_1 << 1)) as usize
    }
}
