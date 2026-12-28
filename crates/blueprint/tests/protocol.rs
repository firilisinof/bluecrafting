use blueprint::{
    BOTTOM, ChunkIssue, EMPTY, JavaVersion, NoticeKind, SUBMERGED, TILE, TILE_AREA, UNGENERATED,
    UNREADABLE,
};

#[test]
fn release_names_match_saved_data_versions_without_rounding_to_nearby_releases() {
    // release/data pairs from the supported releases table in the world import specification
    for (name, data) in [
        ("1.21", 3953),
        ("1.21.1", 3955),
        ("1.21.11", 4671),
        ("26.1", 4786),
        ("26.4.1", 5141),
    ] {
        let version = JavaVersion::from_id(name).unwrap();
        assert_eq!(version.id(), name);
        assert_eq!(version.to_string(), name);
        assert_eq!(version.data(), data);
        assert_eq!(i32::from(version), data);
        assert_eq!(JavaVersion::try_from(data), Ok(version));
        assert_eq!(serde_json::to_string(&version).unwrap(), data.to_string());
        assert_eq!(
            serde_json::from_str::<JavaVersion>(&data.to_string()).unwrap(),
            version
        );
    }
    assert!(JavaVersion::from_id("1.21-rc1").is_none());
    assert!(JavaVersion::try_from(3954).is_err());
    assert!(serde_json::from_str::<JavaVersion>("3954").is_err());
}

#[test]
fn map_warnings_start_after_rgba_and_signed_height_planes() {
    assert_eq!(TILE, 64);
    assert_eq!(TILE_AREA, 4096);
    let mut tile = vec![0; 64 * 64 * 4];
    tile.extend([0u8; 64 * 64 * 2]);
    assert!(ChunkIssue::from_tile(&tile[..tile.len() - 1]).is_err());
    assert!(ChunkIssue::from_tile(&tile).unwrap().is_empty());
    tile.extend(
        br#"[{"chunk":[-1,2],"reason":"bad palette"},{"chunk":[0,3],"reason":"short read"}]"#,
    );
    let warnings = ChunkIssue::from_tile(&tile).unwrap();
    assert_eq!(warnings.len(), 2);
    assert_eq!(
        (warnings[0].chunk, warnings[0].reason.as_str()),
        ([-1, 2], "bad palette")
    );
    assert_eq!(
        (warnings[1].chunk, warnings[1].reason.as_str()),
        ([0, 3], "short read")
    );
    tile.pop();
    assert!(ChunkIssue::from_tile(&tile).is_err());
}

#[test]
fn map_sentinels_and_liquid_flag_stay_distinct_from_real_data() {
    // the map ignores heights through UNREADABLE and scene.wgsl reads the high bit
    let mut heights = [UNGENERATED, EMPTY, UNREADABLE];
    heights.sort();
    assert_eq!(heights[2], UNREADABLE);
    assert!(heights[0] < heights[1] && heights[1] < heights[2]);
    assert!(i32::from(heights[2]) < BOTTOM);
    assert_eq!(SUBMERGED, 0x8000_0000);
}

#[test]
fn only_missing_or_estimated_placements_make_totals_incomplete() {
    use NoticeKind::*;
    for kind in [Unknown, Survival, Split] {
        assert!(kind.incomplete(), "{kind:?}");
    }
    for kind in [InPlace, FromBelow, Flowing, Waterlogged] {
        assert!(!kind.incomplete(), "{kind:?}");
    }
}
