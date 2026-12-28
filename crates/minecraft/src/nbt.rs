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
    let mut input = Input {
        unread: bytes,
        edits: Vec::new(),
    };
    ensure!(input.u8()? == 10, "expected an NBT compound");
    input.string()?;
    input.payload(10, 0, false)?;
    let mut sanitized = Vec::new();
    let data = if input.edits.is_empty() {
        bytes
    } else {
        let mut start = 0;
        for (old, remaining, contents) in input.edits {
            sanitized.extend_from_slice(&bytes[start..bytes.len() - old]);
            sanitized.extend(contents);
            start = bytes.len() - remaining;
        }
        sanitized.extend_from_slice(&bytes[start..]);
        &sanitized
    };
    fastnbt::from_bytes_with_opts(data, fastnbt::DeOpts::new().max_seq_len(262_144))
        .context("invalid NBT")
}

struct Input<'a> {
    unread: &'a [u8],
    // start and end lengths of unread input and the replacement list
    edits: Vec<(usize, usize, Vec<u8>)>,
}

impl<'a> Input<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8]> {
        self.unread.split_off(..n).context("truncated NBT")
    }

    fn u8(&mut self) -> Result<u8> {
        Ok(self.take(1)?[0])
    }

    fn len(&mut self) -> Result<usize> {
        Ok(u32::from_be_bytes(self.take(4)?.try_into()?) as usize)
    }

    fn string(&mut self) -> Result<&'a [u8]> {
        let n = u16::from_be_bytes(self.take(2)?.try_into()?);
        self.take(usize::from(n))
    }

    fn payload(&mut self, kind: u8, depth: u8, sign: bool) -> Result<()> {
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
            8 => {
                self.string()?;
            }
            9 => {
                let child = self.u8()?;
                let count = self.len()?;
                ensure!(count <= 262_144, "NBT list too long ({count})");
                for _ in 0..count {
                    self.payload(child, depth + 1, false)?;
                }
            }
            10 => loop {
                let child = self.u8()?;
                if child == 0 {
                    break;
                }
                let name = self.string()?;
                let face = depth == 2 && matches!(name, b"front_text" | b"back_text");
                if sign && child == 9 && matches!(name, b"messages" | b"filtered_messages") {
                    let start = self.unread;
                    if self.payload(child, depth + 1, false).is_err() {
                        self.unread = start;
                        let flat = self.plain_lines()?;
                        self.edits.push((start.len(), self.unread.len(), flat));
                    }
                } else {
                    self.payload(child, depth + 1, face)?;
                }
            },
            _ => bail!("unknown NBT type {kind}"),
        }
        Ok(())
    }

    // some signs wrap a single line in hundreds of nested extra lists. keep the visible
    // text without giving untrusted NBT more call stack or preserving click commands
    fn plain_lines(&mut self) -> Result<Vec<u8>> {
        let kind = self.u8()?;
        let count = self.len()?;
        ensure!(
            kind == 10 && (1..=4).contains(&count),
            "Invalid sign message list"
        );
        let mut list = vec![8];
        list.extend_from_slice(&(count as u32).to_be_bytes());
        for _ in 0..count {
            let text = self.plain_component()?;
            list.extend_from_slice(&(text.len() as u16).to_be_bytes());
            list.extend_from_slice(&text);
        }
        Ok(list)
    }

    fn plain_component(&mut self) -> Result<Vec<u8>> {
        enum Frame {
            List(u8, usize),
            Object(usize),
        }
        let mut stack = vec![Frame::List(10, 1)];
        let mut parts: Vec<&[u8]> = Vec::new();
        while !stack.is_empty() {
            ensure!(
                stack.len() <= 256 && parts.len() <= 4096,
                "Oversized sign text"
            );
            match stack.last_mut().unwrap() {
                Frame::List(_, 0) => {
                    stack.pop();
                }
                Frame::List(kind, n) => {
                    *n -= 1;
                    match kind {
                        8 => parts.push(self.string()?),
                        10 => {
                            // reserve literal and translation slots before extras, independent of tag order
                            stack.push(Frame::Object(parts.len()));
                            parts.extend([&[][..], &[][..]]);
                        }
                        _ => bail!("Invalid sign component"),
                    }
                }
                Frame::Object(slot) => {
                    let tag = self.u8()?;
                    if tag == 0 {
                        stack.pop();
                        continue;
                    }
                    match (tag, self.string()?) {
                        (8, b"text" | b"") => parts[*slot] = self.string()?,
                        (8, b"translate") => parts[*slot + 1] = self.string()?,
                        (9, b"extra") => stack.push(Frame::List(self.u8()?, self.len()?)),
                        _ => self.payload(tag, 4, false)?,
                    }
                }
            }
        }
        ensure!(
            parts.iter().map(|p| p.len()).sum::<usize>() <= 8192,
            "Oversized sign line"
        );
        Ok(parts.concat())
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

#[cfg(test)]
mod signs {
    use super::*;
    use fastnbt::Value;

    fn sign(depth: usize, face: &str) -> Vec<u8> {
        fn key(data: &mut Vec<u8>, name: &str) {
            data.extend_from_slice(&(name.len() as u16).to_be_bytes());
            data.extend_from_slice(name.as_bytes());
        }
        let mut bytes = vec![10, 0, 0, 9];
        key(&mut bytes, "block_entities");
        bytes.extend([10, 0, 0, 0, 1, 10]);
        key(&mut bytes, face);
        bytes.push(9);
        key(&mut bytes, "messages");
        bytes.extend([10, 0, 0, 0, 2]);
        for _ in 0..depth {
            bytes.push(9);
            key(&mut bytes, "extra");
            bytes.extend([10, 0, 0, 0, 1]);
        }
        bytes.push(8);
        key(&mut bytes, "");
        key(&mut bytes, "Pier");
        bytes.push(0);
        for i in 0..depth {
            if i + 1 == depth {
                bytes.push(8);
                key(&mut bytes, "text");
                key(&mut bytes, "North ");
                bytes.push(10);
                key(&mut bytes, "click_event");
                bytes.push(8);
                key(&mut bytes, "command");
                key(&mut bytes, "forbidden");
                bytes.push(0);
            }
            bytes.push(0);
        }
        bytes.extend([8, 0, 0]);
        key(&mut bytes, "West");
        bytes.extend([0, 0, 0, 0]);
        bytes
    }

    #[test]
    fn nested_extras_flatten_to_ordered_text_only() {
        for side in ["front_text", "back_text"] {
            let value: Value = decode(&sign(90, side)).unwrap();
            let json = serde_json::to_value(value).unwrap();
            assert_eq!(
                json["block_entities"][0][side]["messages"],
                serde_json::json!(["North Pier", "West"])
            );
        }
        assert!(decode::<Value>(&sign(90, "other")).is_err());
        assert!(decode::<Value>(&sign(160, "front_text")).is_err());
        let mut cut = sign(90, "front_text");
        cut.truncate(cut.len() - 20);
        assert!(decode::<Value>(&cut).is_err());
    }
}

#[cfg(test)]
mod properties {
    use super::*;
    use fastnbt::Value;

    struct Rng(u64);

    impl Rng {
        fn seeded(salt: u64) -> (Self, u64) {
            let seed = std::env::var("BLUECRAFTING_PROP_SEED")
                .ok()
                .and_then(|s| s.parse().ok())
                .unwrap_or(0x1f82_a93c_4b7e_510d)
                ^ salt;
            (Self(seed), seed)
        }

        fn next(&mut self) -> u64 {
            self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
            let mut z = self.0;
            z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
            z ^ (z >> 31)
        }

        fn usize(&mut self, upper: usize) -> usize {
            (self.next() % upper as u64) as usize
        }

        fn u8(&mut self) -> u8 {
            self.next() as u8
        }

        fn bool(&mut self) -> bool {
            self.next() & 1 == 1
        }
    }

    fn write_str(out: &mut Vec<u8>, s: &str) {
        out.extend_from_slice(&(s.len() as u16).to_be_bytes());
        out.extend_from_slice(s.as_bytes());
    }

    #[test]
    fn limited_enforces_exact_byte_cap() {
        let (mut rng, seed) = Rng::seeded(60);
        for case in 0..200 {
            let max = rng.usize(256) as u64;
            let len = rng.usize(300);
            let data: Vec<u8> = (0..len).map(|_| rng.u8()).collect();
            let got = limited(data.as_slice(), max);
            if len as u64 <= max {
                assert_eq!(got.unwrap(), data, "seed={seed} case={case}");
            } else {
                assert!(got.is_err(), "seed={seed} case={case} len={len} max={max}");
            }
        }
    }

    #[test]
    fn decode_never_panics_on_arbitrary_or_compound_prefixed_bytes() {
        let (mut rng, _seed) = Rng::seeded(61);
        for case in 0..400 {
            let len = rng.usize(256);
            let mut bytes = Vec::with_capacity(len + 3);
            if case % 2 == 0 {
                bytes.extend([10, 0, 0]);
            }
            for _ in 0..len {
                bytes.push(rng.u8());
            }
            let _ = decode::<Value>(&bytes);
        }
    }

    #[test]
    fn deeply_nested_sign_messages_flatten_independently_of_tag_order() {
        let (mut rng, seed) = Rng::seeded(62);
        let words = ["Pier", "Gate", "North ", "East", "123", "Tower"];
        for case in 0..60 {
            let face = if rng.bool() {
                "front_text"
            } else {
                "back_text"
            };
            let lines = 1 + rng.usize(4);
            let mut bytes = vec![10, 0, 0, 9];
            write_str(&mut bytes, "block_entities");
            bytes.extend([10, 0, 0, 0, 1, 10]);
            write_str(&mut bytes, face);
            bytes.push(9);
            write_str(&mut bytes, "messages");
            bytes.push(10);
            bytes.extend_from_slice(&(lines as u32).to_be_bytes());

            let mut expected = Vec::with_capacity(lines);
            for line in 0..lines {
                // exceed 64 levels on the first line so plain_lines handles the whole list
                let depth = if line == 0 {
                    68 + rng.usize(35)
                } else {
                    1 + rng.usize(6)
                };
                let mut text_parts = Vec::with_capacity(depth);
                let mut after_extra = Vec::with_capacity(depth);
                for level in 0..depth {
                    let word = if level % 7 == 0 || level + 1 == depth {
                        words[rng.usize(words.len())]
                    } else {
                        ""
                    };
                    let translate = if level % 11 == 0 { "key" } else { "" };
                    let put_text_after = rng.bool();
                    let use_empty_key = rng.bool();
                    text_parts.push(format!("{word}{translate}"));

                    // emit optional fields before extra, or defer them until after extra
                    let mut deferred = Vec::new();
                    let emit_fields = |buf: &mut Vec<u8>| {
                        if !word.is_empty() {
                            buf.push(8);
                            write_str(buf, if use_empty_key { "" } else { "text" });
                            write_str(buf, word);
                        }
                        if !translate.is_empty() {
                            buf.push(8);
                            write_str(buf, "translate");
                            write_str(buf, translate);
                        }
                        if level == 0 {
                            buf.push(10);
                            write_str(buf, "click_event");
                            buf.push(8);
                            write_str(buf, "command");
                            write_str(buf, "FORBIDDEN_CMD");
                            buf.push(0);
                        }
                    };
                    if put_text_after {
                        emit_fields(&mut deferred);
                    } else {
                        emit_fields(&mut bytes);
                    }
                    after_extra.push(deferred);
                    if level + 1 < depth {
                        bytes.push(9);
                        write_str(&mut bytes, "extra");
                        bytes.extend([10, 0, 0, 0, 1]);
                    }
                }
                for deferred in after_extra.into_iter().rev() {
                    bytes.extend_from_slice(&deferred);
                    bytes.push(0);
                }
                expected.push(text_parts.concat());
            }
            bytes.extend([0, 0, 0]);

            let decoded: Value = decode(&bytes)
                .unwrap_or_else(|e| panic!("seed={seed} case={case} sign decode failed: {e:#}"));
            let json = serde_json::to_value(decoded).unwrap();
            let serialized = serde_json::to_string(&json).unwrap();
            assert!(
                !serialized.contains("FORBIDDEN_CMD"),
                "seed={seed} case={case}"
            );
            assert_eq!(
                json["block_entities"][0][face]["messages"],
                serde_json::json!(expected),
                "seed={seed} case={case}"
            );

            // truncating a valid nested sign must fail cleanly
            let cut = rng.usize(bytes.len());
            assert!(
                decode::<Value>(&bytes[..cut]).is_err(),
                "seed={seed} case={case} cut={cut}"
            );
        }
    }
}
