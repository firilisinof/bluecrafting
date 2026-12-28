use blueprint::{Selection, State, Volume};

pub enum Part {
    Whole,
    Companion,
    Split,
}

pub fn paired(s: &State) -> bool {
    let id = s.id();
    (id == "pale_moss_carpet" && s.property("bottom") == "false")
        || id == "piston_head"
        || (matches!(id, "piston" | "sticky_piston") && s.property("extended") == "true")
        || id.ends_with("_door")
        || id.ends_with("_bed")
        || matches!(
            id,
            "tall_grass"
                | "large_fern"
                | "tall_seagrass"
                | "sunflower"
                | "lilac"
                | "rose_bush"
                | "peony"
                | "pitcher_plant"
                | "small_dripleaf"
        )
        || (id == "pitcher_crop" && s.property("age").parse::<u8>().unwrap_or_default() >= 3)
}

// always consult the full selection, including the other side of a layer or chunk boundary
pub fn part(volume: &Volume, selection: &Selection, key: u32, s: &State) -> Part {
    let mut pos = volume.bounds.point(key);
    if s.id() == "pale_moss_carpet" {
        // the floor carpet can grow up a wall without using another item
        pos[1] -= 1;
        return if volume.at(pos).is_some_and(|lower| {
            lower.name == s.name
                && lower.property("bottom") == "true"
                && selection.included(volume.bounds.offset(pos))
        }) {
            Part::Companion
        } else {
            Part::Split
        };
    }
    if matches!(s.id(), "piston" | "sticky_piston" | "piston_head") {
        let head = s.id() == "piston_head";
        let sign = if head { -1 } else { 1 };
        let (axis, offset) = match s.property("facing") {
            "north" => (2, -sign),
            "south" => (2, sign),
            "west" => (0, -sign),
            "east" => (0, sign),
            "up" => (1, sign),
            "down" => (1, -sign),
            _ => return Part::Split,
        };
        pos[axis] += offset;
        let Some(mate) = volume.at(pos) else {
            return Part::Split;
        };
        let (base, cap) = if head { (mate, s) } else { (s, mate) };
        if !selection.included(volume.bounds.offset(pos))
            || base.id()
                != if cap.property("type") == "sticky" {
                    "sticky_piston"
                } else {
                    "piston"
                }
            || cap.id() != "piston_head"
            || base.property("extended") != "true"
            || base.property("facing") != cap.property("facing")
        {
            return Part::Split;
        }
        return if head { Part::Companion } else { Part::Whole };
    }
    let bed = s.id().ends_with("_bed");
    let field = if bed { "part" } else { "half" };
    let (main, other) = if bed {
        ("foot", "head")
    } else {
        ("lower", "upper")
    };
    let sign = match s.property(field) {
        v if v == main => 1,
        v if v == other => -1,
        _ => return Part::Split,
    };
    if bed {
        match s.property("facing") {
            "north" => pos[2] -= sign,
            "south" => pos[2] += sign,
            "east" => pos[0] += sign,
            "west" => pos[0] -= sign,
            _ => return Part::Split,
        }
    } else {
        pos[1] += sign;
    }
    let Some(mate) = volume.at(pos) else {
        return Part::Split;
    };
    if !selection.included(volume.bounds.offset(pos))
        || mate.name != s.name
        || mate.property(field) != if sign == 1 { other } else { main }
        || (bed || s.id().ends_with("_door")) && mate.property("facing") != s.property("facing")
        || s.id().ends_with("_door") && mate.property("hinge") != s.property("hinge")
    {
        Part::Split
    } else if sign == 1 {
        Part::Whole
    } else {
        Part::Companion
    }
}
