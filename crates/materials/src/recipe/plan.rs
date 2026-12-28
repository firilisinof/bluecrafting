use std::collections::BTreeMap;

use anyhow::Result;

use super::{Graph, Source};

fn add(total: &mut Option<u64>, extra: Option<u64>) {
    *total = total.and_then(|n| n.checked_add(extra?));
}

impl Graph {
    /// Combine every use of a product before rounding to whole batches.
    /// Missing conversions and unrepresentable amounts stay visible as unknown.
    pub fn requirements<'a>(
        &'a self,
        items: impl IntoIterator<Item = (&'a str, u64)>,
        mut check: impl FnMut() -> Result<()>,
    ) -> Result<BTreeMap<&'a str, Option<u64>>> {
        let mut need = BTreeMap::new();
        let mut smelts = Some(0_u64);
        for (id, count) in items {
            if count != 0 {
                add(need.entry(id).or_insert(Some(0)), Some(count));
            }
        }
        for (i, (output, batch)) in self.products().enumerate() {
            if i.is_multiple_of(256) {
                check()?;
            }
            let Some(amount) = need.remove(output) else {
                continue;
            };
            let runs = amount.map(|n| n.div_ceil(batch.yield_count));
            if batch.smelt {
                add(&mut smelts, runs);
            }
            for (id, units) in &batch.ingredients {
                add(
                    need.entry(id).or_insert(Some(0)),
                    runs.and_then(|n| n.checked_mul(*units)),
                );
            }
        }
        if smelts != Some(0) {
            add(
                need.entry("coal").or_insert(Some(0)),
                smelts.map(|n| n.div_ceil(8)),
            );
        }
        for (id, total) in &mut need {
            if self.source(id) != Source::Gather {
                *total = None;
            }
        }
        check()?;
        Ok(need)
    }
}

#[cfg(test)]
mod tests;
