use eyre::Context;

pub mod cpu;
pub mod instruction;
pub mod memory;
pub mod soc;

fn main() -> eyre::Result<()> {
    color_eyre::install()?;

    let mut soc = soc::Soc::default();

    soc.load_file("./test/prog.bin")
        .wrap_err("Failed to load file")?;

    soc.start().wrap_err("Failed to start SoC")?;

    Ok(())
}
