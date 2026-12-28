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
