use blueprint::{Bounds, Decoration, State, Volume};

fn crop() -> Volume {
    Volume {
        bounds: Bounds::from_corners([-2, 0], [-1, 0], -1, -1),
        palette: ["air", "stone"]
            .map(|name| State {
                name: format!("minecraft:{name}"),
                properties: Default::default(),
            })
            .to_vec(),
        sections: vec![vec![0, 1]],
        decorations: vec![Decoration {
            id: "frame".into(),
            kind: "minecraft:item_frame".into(),
            anchor: [-1, -1, 0],
            position: [-0.5, -0.5, 0.5],
            rotation: [0.; 2],
            details: Default::default(),
        }],
    }
}

#[test]
fn anchors_and_palette_indices_must_refer_to_the_saved_crop() {
    let v = crop();
    let mut packet = v.encode().unwrap();
    assert_eq!(Volume::decode(&packet).unwrap(), v);

    // the last index of the only section points to stone, slot two is out of range
    let end = packet.len();
    packet[end - 2..].copy_from_slice(&2u16.to_le_bytes());
    assert!(Volume::decode(&packet).is_err());

    for axis in 0..3 {
        for outside in [v.bounds.min[axis] - 1, v.bounds.max[axis] + 1] {
            let mut invalid = crop();
            invalid.decorations[0].anchor[axis] = outside;
            assert!(invalid.validate().is_err(), "axis {axis}, anchor {outside}");
        }
    }
}

#[test]
fn attached_art_and_free_frames_have_different_selection_slots() {
    use blueprint::{Class, Selection};

    let mut v = crop();
    let mut selection = Selection::new(&v);
    selection.set_override(1, Some(false));
    assert_eq!(v.decoration_key(0), 2);
    assert!(selection.included(v.decoration_key(0)));
    for (detail, block) in [
        ("sign", "oak_wall_sign"),
        ("hanging_sign", "oak_wall_hanging_sign"),
        ("banner", "blue_wall_banner"),
        ("decorated_pot", "decorated_pot"),
    ] {
        v.decorations[0].kind = format!("minecraft:{detail}");
        v.palette[1].name = format!("minecraft:{block}");
        v.palette[1]
            .properties
            .insert("facing".into(), "west".into());
        let state = v.at([-1, -1, 0]).unwrap();
        assert_eq!(state.property("facing"), "west");
        assert_eq!(state.property("missing"), "");
        assert_eq!(v.decoration_key(0), 1);
        assert!(!selection.included(v.decoration_key(0)));
        assert!(Selection::decode(vec![0, 8, 16], &v).is_err());
    }

    let mut detected = Selection::new(&v);
    detected.set_suggestion(1, Class::Construction, false);
    assert_eq!(selection.apply_suggestions(&detected), Ok(true));
    assert_eq!(selection.apply_suggestions(&detected), Ok(false));
    // construction (1) plus the existing manual exclusion (8), no separate art decision
    assert_eq!(selection.into_bytes(), [0, 9, 0]);
}

#[test]
fn crop_limits_include_the_last_allowed_block_and_chunk() {
    let full = Bounds::from_corners([0, 0], [999, 999], -64, -1);
    assert_eq!(full.validate(), Ok(full));
    assert_eq!(full.volume(), 64_000_000);
    assert!(
        Bounds::from_corners([0, 0], [999, 999], -64, 0)
            .validate()
            .is_err()
    );

    let max_chunks = Bounds::from_corners([0, 0], [1023, 1023], 319, 319);
    assert_eq!(max_chunks.validate(), Ok(max_chunks));
    assert!(
        Bounds::from_corners([-1, 0], [1023, 1023], 319, 319)
            .validate()
            .is_err()
    );
    for axis in 0..3 {
        let mut reversed = full;
        reversed.min[axis] = reversed.max[axis] + 1;
        assert!(reversed.validate().is_err(), "reversed axis {axis}");
    }
}

#[test]
fn invalid_volume_fields_fail_before_serialization() {
    let invalid = |field, edit: fn(&mut Volume)| {
        let mut v = crop();
        edit(&mut v);
        assert!(v.encode().is_err(), "{field}");
    };
    invalid("no palette", |v| v.palette.clear());
    invalid("non-air entry zero", |v| v.palette.swap(0, 1));
    invalid("unnamed state", |v| v.palette[1].name.clear());
    invalid("missing section", |v| v.sections.clear());
    invalid("empty section", |v| v.sections[0].clear());
    invalid("long section", |v| v.sections[0].push(0));
    invalid("unnamed decoration", |v| v.decorations[0].id.clear());
    invalid("reused id", |v| {
        v.decorations.push(v.decorations[0].clone())
    });
    invalid("nonfinite position", |v| {
        v.decorations[0].position[0] = f64::INFINITY
    });
    invalid("nonfinite rotation", |v| {
        v.decorations[0].rotation[1] = f32::NAN
    });
}

#[test]
fn palette_and_decoration_counts_allow_all_65536_slots() {
    let mut v = crop();
    v.palette.resize(65_536, v.palette[1].clone());
    v.sections[0][1] = u16::MAX;
    assert_eq!(v.validate(), Ok(()));
    v.palette.push(v.palette[1].clone());
    assert!(v.validate().is_err());

    let mut v = crop();
    let frame = v.decorations.pop().unwrap();
    v.decorations = (0..65_536)
        .map(|i| Decoration {
            id: i.to_string(),
            ..frame.clone()
        })
        .collect();
    assert_eq!(v.validate(), Ok(()));
    v.decorations.push(frame);
    assert!(v.validate().is_err());
}

fn header_len(bytes: &[u8]) -> usize {
    u32::from_le_bytes(bytes[..4].try_into().unwrap()) as usize
}

// a trailing JSON space changes only the length, leaving the payload well formed
fn extend_header(bytes: &mut Vec<u8>) {
    let size = header_len(bytes);
    bytes.insert(4 + size, b' ');
    bytes[..4].copy_from_slice(&((size + 1) as u32).to_le_bytes());
}

#[test]
fn crop_metadata_accepts_sixteen_mib_and_rejects_one_more_byte_in_both_directions() {
    let mut v = crop();
    let size = 16 * 1024 * 1024;
    let padding = size - header_len(&v.encode().unwrap());
    v.decorations[0].id.push_str(&"x".repeat(padding));
    let mut packet = v.encode().unwrap();
    assert_eq!(header_len(&packet), size);
    assert_eq!(Volume::decode(&packet).unwrap(), v);

    extend_header(&mut packet);
    assert!(Volume::decode(&packet).is_err());
    v.decorations[0].id.push('x');
    assert!(v.encode().is_err());
}
