use blueprint::{Bounds, Decoration, Detail, Models, Shape, State, Volume};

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

    // A two-block section can contain one uniform index or two individual indices.
    // Even complete sections of zero or three indices have the wrong size.
    let header = &packet[..packet.len() - 6];
    for count in [0u16, 3] {
        let mut malformed = header.to_vec();
        malformed.extend(count.to_le_bytes());
        malformed.extend(vec![0; usize::from(count) * 2]);
        assert!(Volume::decode(&malformed).is_err());
    }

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

fn frame_models() -> Models {
    Models {
        states: vec![Shape::default(); 2],
        faces: vec![[[0.; 4]; 6]],
        pixels: vec![255; 4096],
        extras: vec![Detail {
            shape: Shape {
                end: 1,
                ..Shape::default()
            },
            anchor: 1,
            key: 2,
        }],
        ..Models::default()
    }
}

#[test]
fn preview_cannot_give_a_free_frame_the_selection_key_of_its_anchor_block() {
    let v = crop();
    let mut models = frame_models();
    let packet = models.encode().unwrap();
    let decoded = Models::decode(&packet, &v).unwrap();
    assert_eq!(decoded.extras[0].key, 2);

    // the frame and the block share a location, but the player can remove either one
    models.extras[0].key = 1;
    assert!(Models::decode(&models.encode().unwrap(), &v).is_err());
}

#[test]
fn preview_allows_omitted_and_attached_details_but_not_reused_frame_keys() {
    let mut v = crop();
    v.palette[1].name = "minecraft:oak_sign".into();
    v.decorations.push(Decoration {
        kind: "minecraft:sign".into(),
        id: "text".into(),
        ..v.decorations[0].clone()
    });
    let mut models = frame_models();
    let frame = models.extras[0];
    let sign = Detail { key: 1, ..frame };
    for details in [vec![frame, sign], vec![sign], vec![frame], vec![]] {
        models.extras = details;
        let bytes = models.encode().unwrap();
        let decoded = Models::decode(&bytes, &v).unwrap();
        assert_eq!(decoded.extras.len(), models.extras.len());
        assert_eq!(Models::icons(&bytes, 2).is_ok(), models.extras.is_empty());
    }
    for details in [
        vec![frame, frame],
        vec![frame, sign, frame],
        vec![Detail { key: 3, ..sign }],
        vec![Detail { anchor: 0, ..frame }],
        vec![Detail { anchor: 2, ..frame }],
        vec![Detail {
            shape: Shape {
                start: 1,
                end: 0,
                ..frame.shape
            },
            ..frame
        }],
        vec![Detail {
            shape: Shape {
                end: 2,
                ..frame.shape
            },
            ..frame
        }],
    ] {
        models.extras = details;
        assert!(Models::decode(&models.encode().unwrap(), &v).is_err());
    }

    // a second attached detail may share the same selection and anchor
    v.decorations.push(Decoration {
        id: "more text".into(),
        ..v.decorations[1].clone()
    });
    v.validate().unwrap();
    models.extras = vec![sign, sign, frame];
    let decoded = Models::decode(&models.encode().unwrap(), &v).unwrap();
    assert_eq!(decoded.extras.len(), 3);
    models.extras = vec![sign; 3];
    assert!(Models::decode(&models.encode().unwrap(), &v).is_err());
}

#[test]
fn model_header_accepts_thirty_two_mib_and_rejects_one_more_byte() {
    let size = 32 * 1024 * 1024;
    let mut models = Models {
        pixels: vec![1; 4096],
        ..Models::default()
    };
    models.names.insert("a".into(), String::new());
    let padding = size - header_len(&models.encode().unwrap());
    models.names.insert("a".into(), "x".repeat(padding));
    let mut packet = models.encode().unwrap();
    assert_eq!(header_len(&packet), size);
    let decoded = Models::icons(&packet, 0).unwrap();
    assert_eq!(decoded.names["a"].len(), padding);
    drop(decoded);
    extend_header(&mut packet);
    assert!(Models::icons(&packet, 0).is_err());
    models.names.get_mut("a").unwrap().push('x');
    assert!(models.encode().is_err());
}

#[test]
fn atlas_must_have_one_to_4096_complete_rgba_rows() {
    let mut models = Models::default();
    for size in [0, 256, 4095, 4096, 4097, 4096 * 4096, 4097 * 4096] {
        models.pixels.resize(size, 97);
        let packet = models.encode().unwrap();
        let atlas = Models::icons(&packet, 0);
        if matches!(size, 4096 | 16_777_216) {
            assert_eq!(atlas.unwrap().pixels, models.pixels);
        } else {
            assert!(atlas.is_err(), "{size} bytes");
        }
    }
}

#[test]
fn last_model_face_survives_the_transfer_but_an_extra_face_is_rejected() {
    let mut models = Models {
        states: vec![Shape {
            end: 500_000,
            ..Shape::default()
        }],
        faces: vec![[[0.; 4]; 6]; 500_001],
        pixels: vec![255; 4096],
        ..Models::default()
    };
    assert!(models.encode().is_err());
    models.faces.pop();
    models.faces.last_mut().unwrap()[0][0] = 0.75;
    let packet = models.encode().unwrap();
    drop(models);
    let decoded = Models::icons(&packet, 1).unwrap();
    assert_eq!(decoded.faces.len(), 500_000);
    assert_eq!(decoded.faces[499_999][0][0], 0.75);
    drop(decoded);
    drop(packet);

    // use a complete payload so a missing-byte check cannot mask an excessive face count
    let header = b"[[],[],500001,{},4096]";
    let mut over = (header.len() as u32).to_le_bytes().to_vec();
    over.extend(header);
    over.resize(4 + header.len() + 500_001 * 96 + 4096, 0);
    assert!(Models::icons(&over, 0).is_err());
}

#[test]
fn the_largest_crop_reopens_with_the_full_face_and_atlas_budgets() {
    // starting one block before a seam spans 64 chunks on each horizontal axis
    let bounds = Bounds::from_corners([15, 15], [1014, 1014], -64, -1);
    let v = Volume {
        bounds,
        sections: vec![vec![1]; bounds.sections().volume() as usize],
        decorations: vec![],
        ..crop()
    };
    let reopened = Volume::decode(&v.encode().unwrap()).unwrap();
    assert_eq!(reopened, v);
    assert_eq!(reopened.bounds.volume(), 64_000_000);
    assert_eq!(reopened.bounds.section_counts(), [64, 4, 64]);
    assert_eq!(reopened.at(bounds.max).unwrap().id(), "stone");

    let mut models = Models {
        states: vec![
            Shape::default(),
            Shape {
                end: 500_000,
                ..Shape::default()
            },
        ],
        faces: vec![[[0.; 4]; 6]; 500_000],
        pixels: vec![255; 1024 * 4096 * 4 + 1],
        ..Models::default()
    };
    assert_eq!(
        models.encode().unwrap_err(),
        "Too much model detail. Choose a smaller crop."
    );
    models.pixels.pop();
    models.pixels[16_777_215] = 87;
    models.faces[499_999][5][3] = 0.875;
    let packet = models.encode().unwrap();
    drop(models);
    assert_eq!(packet.len() - 4 - header_len(&packet), 64_777_216);
    let preview = Models::decode(&packet, &reopened).unwrap();
    assert_eq!(preview.states[1].end, 500_000);
    assert_eq!(preview.faces[499_999][5][3], 0.875);
    assert_eq!(preview.pixels.len(), 16_777_216);
    assert_eq!(preview.pixels[16_777_215], 87);
}
