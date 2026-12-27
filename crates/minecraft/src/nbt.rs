use std::io::Read;

use anyhow::{Context, Result, bail, ensure};
use serde::de::DeserializeOwned;

pub fn limited(reader: impl Read, max: u64) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    reader.take(max + 1).read_to_end(&mut bytes)?;
    ensure!(
        bytes.len() as u64 <= max,
        "data exceeds the {max} byte limit"
    );
    Ok(bytes)
}

// cap recursion and array lengths before fastnbt visits even the skipped subtrees
pub fn decode<T: DeserializeOwned>(bytes: &[u8]) -> Result<T> {
    let mut input = Input(bytes);
    ensure!(input.u8()? == 10, "expected an NBT compound");
    input.string()?;
    input.payload(10, 0)?;
    fastnbt::from_bytes_with_opts(bytes, fastnbt::DeOpts::new().max_seq_len(262_144))
        .context("invalid NBT")
}

struct Input<'a>(&'a [u8]);

impl Input<'_> {
    fn take(&mut self, n: usize) -> Result<&[u8]> {
        self.0.split_off(..n).context("truncated NBT")
    }

    fn u8(&mut self) -> Result<u8> {
        Ok(self.take(1)?[0])
    }

    fn len(&mut self) -> Result<usize> {
        Ok(u32::from_be_bytes(self.take(4)?.try_into()?) as usize)
    }

    fn string(&mut self) -> Result<()> {
        let n = u16::from_be_bytes(self.take(2)?.try_into()?);
        self.take(usize::from(n))?;
        Ok(())
    }

    fn payload(&mut self, kind: u8, depth: u8) -> Result<()> {
        ensure!(depth <= 64, "NBT nesting exceeds 64 levels");
        match kind {
            1..=6 => {
                self.take([0, 1, 2, 4, 8, 4, 8][kind as usize])?;
            }
            7 | 11 | 12 => {
                let width = match kind {
                    7 => 1,
                    11 => 4,
                    _ => 8,
                };
                let n = self.len()?;
                self.take(n.checked_mul(width).context("array too large")?)?;
            }
            8 => self.string()?,
            9 => {
                let child = self.u8()?;
                let count = self.len()?;
                ensure!(count <= 262_144, "NBT list too long ({count})");
                for _ in 0..count {
                    self.payload(child, depth + 1)?;
                }
            }
            10 => loop {
                let child = self.u8()?;
                if child == 0 {
                    break;
                }
                self.string()?;
                self.payload(child, depth + 1)?;
            },
            _ => bail!("unknown NBT type {kind}"),
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_nested_or_truncated_data() {
        for bytes in [
            [10, 0, 0].repeat(70),
            vec![10, 0, 0, 7, 0, 0, 255, 255, 255, 255],
        ] {
            assert!(decode::<fastnbt::Value>(&bytes).is_err());
        }
        assert!(limited(&[1, 2, 3][..], 2).is_err());
    }
}
