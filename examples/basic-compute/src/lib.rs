use wasmsl::{CargoSource, SpirvModule};

pub fn compile() -> anyhow::Result<Vec<SpirvModule>> {
    let shader_crate = "basic-compute-shader";
    let mut compiler = wasmsl::Compiler::new(CargoSource::new(shader_crate));
    compiler.add_entry_point("bla");
    compiler.compile()
}

#[cfg(test)]
mod tests {
    use super::*;
    use anyhow::ensure;
    use rspirv2::dis::DisContext;
    use std::io::Write;
    use std::process::{Command, Stdio};

    #[test]
    pub fn test() -> anyhow::Result<()> {
        {
            // test spirv-val installed
            let output = Command::new("spirv-val").arg("--version").output();
            ensure!(
                matches!(output, Ok(out) if out.status.success()),
                "`spirv-val --version` failed, missing `nix develop`?"
            );
        }

        let modules = compile()?;
        for module in modules {
            let mut val = Command::new("spirv-val")
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()?;
            let mut stdin = val.stdin.take().unwrap();
            module.module.write_bytes(&mut stdin)?;
            stdin.flush()?;
            drop(stdin);

            let output = val.wait_with_output()?;
            if !output.status.success() {
                panic!(
                    "spirv-val failed on entry point `{}`!\n{}\n\nspirv dump:\n{}",
                    module.name,
                    String::from_utf8_lossy(&output.stderr),
                    module.module.dis(DisContext::default())
                );
            }
        }

        Ok(())
    }
}
