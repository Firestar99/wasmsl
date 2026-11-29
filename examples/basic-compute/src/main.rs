use basic_compute::compile;
use rspirv2::dis::DisOptions;

pub fn main() -> anyhow::Result<()> {
    env_logger::init();

    let modules = compile()?;
    for module in modules {
        println!(
            "Disassembly of Module {}:\n{}",
            module.name,
            module.module.dis(DisOptions::default())
        );

        let mut bytes = Vec::new();
        module.module.write_bytes(&mut bytes)?;
        std::fs::write(
            format!("{}/dump/{}.spv", env!("CARGO_MANIFEST_DIR"), module.name),
            bytes,
        )?;
    }
    Ok(())
}
