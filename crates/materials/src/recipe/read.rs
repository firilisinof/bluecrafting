use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

use super::{Book, Method, Recipe};

const RECIPES: &str = "data/minecraft/recipe/";
const TAGS: &str = "data/minecraft/tags/item/";
const MAX_CHOICES: usize = 64;
const MAX_FILE: usize = 64 * 1024;

fn id(name: &str) -> Option<&str> {
    let name = name.strip_prefix("minecraft:").unwrap_or(name);
    (!name.is_empty()
        && name != "air"
        && name.len() <= 128
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_'))
    .then_some(name)
}

fn name(field: &Value) -> Option<&str> {
    id(field.as_str()?)
}

#[derive(Default)]
struct Tags<'a> {
    files: BTreeMap<&'a str, &'a [u8]>,
    resolved: BTreeMap<String, Option<Vec<String>>>,
}

impl Tags<'_> {
    fn members(&mut self, tag: &str, depth: usize) -> Option<&[String]> {
        // a tag already in progress has no members until it resolves
        if !self.resolved.contains_key(tag) {
            if depth >= 16 || self.resolved.len() >= 512 {
                return None;
            }
            self.resolved.insert(tag.to_string(), None);
            let bytes = *self.files.get(tag)?;
            let record = json(bytes)?;
            let values = record.get("values")?.as_array()?;
            if !(1..=MAX_CHOICES).contains(&values.len()) {
                return None;
            }
            let mut items = BTreeSet::new();
            for entry in values {
                let key = entry.as_str()?;
                if let Some(nested) = key.strip_prefix('#') {
                    items.extend(self.members(id(nested)?, depth + 1)?.iter().cloned());
                } else {
                    items.insert(id(key)?.to_string());
                }
                if items.len() > MAX_CHOICES {
                    return None;
                }
            }
            self.resolved
                .insert(tag.to_string(), Some(items.into_iter().collect()));
        }
        self.resolved.get(tag)?.as_deref()
    }

    fn ingredient(&mut self, value: &Value) -> Option<Vec<String>> {
        let options = value
            .as_array()
            .map_or_else(|| std::slice::from_ref(value), Vec::as_slice);
        if !(1..=MAX_CHOICES).contains(&options.len()) {
            return None;
        }
        let mut choices = BTreeSet::new();
        for entry in options {
            // 1.21.2 changed ingredient objects to resource IDs and #tags
            if let Some(key) = entry.as_str() {
                if let Some(tag) = key.strip_prefix('#') {
                    if value.is_array() {
                        return None;
                    }
                    choices.extend(self.members(id(tag)?, 0)?.iter().cloned());
                } else {
                    choices.insert(id(key)?.to_owned());
                }
            } else {
                match (entry.get("item"), entry.get("tag")) {
                    (Some(item), None) => {
                        choices.insert(name(item)?.to_string());
                    }
                    (None, Some(tag)) => {
                        choices.extend(self.members(name(tag)?, 0)?.iter().cloned())
                    }
                    _ => return None,
                }
            }
            if choices.len() > MAX_CHOICES {
                return None;
            }
        }
        Some(choices.into_iter().collect())
    }
}

fn json(bytes: &[u8]) -> Option<Value> {
    if bytes.len() > MAX_FILE {
        return None;
    }
    serde_json::from_slice(bytes).ok()
}

fn shaped(r: &Value) -> Option<Vec<&Value>> {
    let rows = r.get("pattern")?.as_array()?;
    let key = r.get("key")?.as_object()?;
    let width = rows.first()?.as_str()?.chars().count();
    if rows.len() > 3 || !(1..=3).contains(&width) || key.len() > 9 {
        return None;
    }
    let mut used = BTreeSet::new();
    let mut slots = Vec::new();
    for row in rows {
        let text = row.as_str()?;
        if text.chars().count() != width {
            return None;
        }
        for mark in text.chars().filter(|c| *c != ' ') {
            used.insert(mark);
            slots.push(key.get(&mark.to_string())?);
        }
    }
    (used.len() == key.len()).then_some(slots)
}

fn fixed(path: &str, kind: &str, r: &Value, tags: &mut Tags) -> Option<(String, Recipe)> {
    let result = r.get("result")?;
    let output = name(result.get("id").unwrap_or(result))?.to_string();
    let yield_count = match result.get("count") {
        None => 1,
        Some(n) => n.as_u64().filter(|n| (1..=64).contains(n))?,
    };
    let single = || Some(vec![r.get("ingredient")?]);
    let (method, inputs) = match kind {
        "crafting_shaped" => (Method::Craft, shaped(r)?),
        "crafting_transmute" => (Method::Craft, vec![r.get("input")?, r.get("material")?]),
        "crafting_shapeless" => {
            let slots = r.get("ingredients")?.as_array()?;
            if slots.len() > 9 {
                return None;
            }
            (Method::Craft, slots.iter().collect())
        }
        "smelting" => (Method::Smelt, single()?),
        "stonecutting" => (Method::Cut, single()?),
        "blasting" => (Method::Blast, single()?),
        "smoking" => (Method::Smoke, single()?),
        "campfire_cooking" => (Method::Campfire, single()?),
        "smithing_transform" => (
            Method::Smith,
            ["template", "base", "addition"]
                .into_iter()
                .filter_map(|field| r.get(field))
                .collect(),
        ),
        _ => return None,
    };
    if inputs.is_empty() {
        return None;
    }
    let slots = inputs
        .into_iter()
        .map(|v| tags.ingredient(v))
        .collect::<Option<_>>()?;
    Some((
        output,
        Recipe {
            id: id(path)?.to_string(),
            method,
            yield_count,
            slots,
        },
    ))
}

pub(super) fn parse<'a>(files: impl Iterator<Item = (&'a str, &'a [u8])>) -> Book {
    let mut tags = Tags::default();
    let mut recipes = BTreeMap::new();
    let mut book = Book::default();
    for (path, data) in files {
        let Some(stem) = path.strip_suffix(".json") else {
            continue;
        };
        if let Some(key) = stem.strip_prefix(RECIPES) {
            if recipes.len() < 4096 {
                recipes.insert(key, data);
            } else {
                book.invalid += 1;
            }
        } else if let Some(key) = stem.strip_prefix(TAGS) {
            tags.files.insert(key, data);
        }
    }
    // limit the expanded slots independently of the size of the original archive
    let mut remaining = 128 * 1024;
    for (key, bytes) in recipes {
        let Some(r) = json(bytes) else {
            book.invalid += 1;
            continue;
        };
        let kind = name(&r["type"]).unwrap_or("");
        // transmuting a single box or bundle has a fixed item cost, cloning maps does not
        if kind.starts_with("crafting_special_")
            || matches!(
                kind,
                "crafting_decorated_pot"
                    | "smithing_trim"
                    | "brewing"
                    | "crafting_dye"
                    | "crafting_imbue"
            )
            || kind == "crafting_transmute"
                && (r.get("material_count").is_some()
                    || r.get("add_material_count_to_result")
                        .is_some_and(|v| v.as_bool() != Some(false)))
        {
            book.dynamic += 1;
            book.special.insert(kind.to_string());
            continue;
        }
        if let Some((output, recipe)) = fixed(key, kind, &r, &mut tags)
            && let Some(n) = usize::checked_sub(remaining, recipe.slots.iter().map(Vec::len).sum())
        {
            remaining = n;
            book.choices.entry(output).or_default().push(recipe);
        } else {
            book.invalid += 1;
        }
    }
    book
}

#[cfg(test)]
mod tests;
