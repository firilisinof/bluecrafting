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
    fn list_limit_accepts_exactly_262144_entries_and_rejects_more_before_reading() {
        // tag_list of bytes named x inside an unnamed compound
        let mut bytes = vec![10, 0, 0, 9, 0, 1, b'x', 1];
        bytes.extend(262_144u32.to_be_bytes());
        bytes.extend(std::iter::repeat_n(7, 262_144));
        bytes.push(0);
        let decoded: std::collections::BTreeMap<String, Vec<i8>> = decode(&bytes).unwrap();
        assert_eq!(decoded["x"], vec![7; 262_144]);

        bytes[8..12].copy_from_slice(&262_145u32.to_be_bytes());
        bytes.truncate(12);
        let error = decode::<fastnbt::Value>(&bytes).unwrap_err();
        assert_eq!(error.to_string(), "NBT list too long (262145)");
    }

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
    use proptest::prelude::*;
    use proptest::test_runner::{FileFailurePersistence, RngSeed};

    fn prop_config(cases: u32, salt: u64) -> ProptestConfig {
        let default = ProptestConfig::default();
        let rng_seed = if std::env::var_os("PROPTEST_RNG_SEED").is_some() {
            default.rng_seed
        } else {
            let seed = std::env::var("BLUECRAFTING_PROP_SEED")
                .ok()
                .and_then(|s| s.parse::<u64>().ok())
                .unwrap_or(0x1f82_a93c_4b7e_510d)
                ^ salt;
            RngSeed::Fixed(seed)
        };
        ProptestConfig {
            cases,
            max_shrink_iters: 10_000,
            rng_seed,
            failure_persistence: Some(Box::new(FileFailurePersistence::WithSource(
                "proptest-regressions",
            ))),
            ..default
        }
    }

    fn write_str(out: &mut Vec<u8>, s: &str) {
        out.extend_from_slice(&(s.len() as u16).to_be_bytes());
        out.extend_from_slice(s.as_bytes());
    }

    proptest! {
        #![proptest_config(prop_config(512, 60))]

        #[test]
        fn limited_enforces_exact_byte_cap(
            max in 0u64..=256,
            exact_bias in any::<bool>(),
            delta in -2isize..=2,
            data in prop::collection::vec(any::<u8>(), 0..=300),
        ) {
            let mut buf = data;
            if exact_bias {
                let target = (max as isize + delta).clamp(0, 300) as usize;
                buf.resize(target, 0x5a);
            }
            let got = limited(buf.as_slice(), max);
            if buf.len() as u64 <= max {
                prop_assert_eq!(got.unwrap(), buf);
            } else {
                prop_assert!(got.is_err());
            }
        }

        #[test]
        fn decode_never_panics_on_arbitrary_or_compound_prefixed_bytes(
            prefixed in any::<bool>(),
            payload in prop::collection::vec(any::<u8>(), 0..=256),
        ) {
            let mut bytes = Vec::with_capacity(payload.len() + 3);
            if prefixed {
                bytes.extend([10, 0, 0]);
            }
            bytes.extend_from_slice(&payload);
            let _ = decode::<Value>(&bytes);
        }
    }

    proptest! {
        #![proptest_config(prop_config(128, 62))]

        #[test]
        fn deeply_nested_sign_messages_flatten_independently_of_tag_order(
            front in any::<bool>(),
            extra_depths in prop::collection::vec(1usize..=6, 0..=3),
            first_depth in 68usize..=102,
            word_picks in prop::collection::vec((0usize..6, any::<bool>(), any::<bool>()), 1..=32),
            cut_raw in 0usize..4096,
        ) {
            let words = ["Pier", "Gate", "North ", "East", "123", "Tower"];
            let face = if front { "front_text" } else { "back_text" };
            let mut depths = vec![first_depth];
            depths.extend(extra_depths);
            let mut bytes = vec![10, 0, 0, 9];
            write_str(&mut bytes, "block_entities");
            bytes.extend([10, 0, 0, 0, 1, 10]);
            write_str(&mut bytes, face);
            bytes.push(9);
            write_str(&mut bytes, "messages");
            bytes.push(10);
            bytes.extend_from_slice(&(depths.len() as u32).to_be_bytes());

            let mut expected = Vec::with_capacity(depths.len());
            let mut cursor = 0usize;
            for depth in depths {
                let mut text_parts = Vec::with_capacity(depth);
                let mut after_extra = Vec::with_capacity(depth);
                for level in 0..depth {
                    let (w_idx, put_text_after, use_empty_key) = word_picks[cursor % word_picks.len()];
                    cursor += 1;
                    let word = if level % 7 == 0 || level + 1 == depth {
                        words[w_idx]
                    } else {
                        ""
                    };
                    let translate = if level % 11 == 0 { "key" } else { "" };
                    text_parts.push(format!("{word}{translate}"));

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

            let decoded: Value = decode(&bytes).unwrap();
            let json = serde_json::to_value(decoded).unwrap();
            let serialized = serde_json::to_string(&json).unwrap();
            prop_assert!(!serialized.contains("FORBIDDEN_CMD"));
            prop_assert_eq!(
                &json["block_entities"][0][face]["messages"],
                &serde_json::json!(expected)
            );

            let cut = cut_raw % bytes.len();
            prop_assert!(decode::<Value>(&bytes[..cut]).is_err());
        }
    }
}
