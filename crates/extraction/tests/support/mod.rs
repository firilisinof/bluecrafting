use blueprint::{Bounds, State, Volume};

pub fn volume(bounds: Bounds, block: impl Fn([i32; 3]) -> &'static str) -> Volume {
    let mut ids = vec!["air"];
    let sections = (0..bounds.sections().volume())
        .map(|slot| {
            let b = bounds.section(slot);
            (0..b.volume())
                .map(|k| {
                    let id = block(b.point(k));
                    ids.iter().position(|&s| s == id).unwrap_or_else(|| {
                        ids.push(id);
                        ids.len() - 1
                    }) as u16
                })
                .collect()
        })
        .collect();
    let palette = ids
        .into_iter()
        .map(|id| State {
            name: format!("minecraft:{id}"),
            properties: Default::default(),
        })
        .collect();
    let v = Volume {
        bounds,
        sections,
        palette,
        decorations: Vec::new(),
    };
    v.validate().unwrap();
    v
}
