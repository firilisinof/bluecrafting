use std::{
    fs,
    io::Write,
    path::Path,
    time::{Duration, Instant},
};

use axum::{
    Router,
    body::{Body, to_bytes},
    extract::Request,
    http::{Method, StatusCode, header},
};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use blueprint::{
    Bounds, Card, CropStatus, DetectionStatus, GameStatus, JavaVersion, MaterialRequest, Materials,
    Models, OpenBuild, Opening, Rename, SaveRequest, Saved, Selection, THUMBNAIL, Volume,
};
use flate2::{Compression, write::GzEncoder};
use serde::de::DeserializeOwned;
use serde_json::json;
use tower::ServiceExt;

use crate::{ADDRESS, ASSETS, app, open_database};

fn nbt_str(out: &mut Vec<u8>, s: &str) {
    out.extend_from_slice(&(s.len() as u16).to_be_bytes());
    out.extend_from_slice(s.as_bytes());
}

fn nbt_int(out: &mut Vec<u8>, name: &str, v: i32) {
    out.push(3);
    nbt_str(out, name);
    out.extend_from_slice(&v.to_be_bytes());
}

fn nbt_string(out: &mut Vec<u8>, name: &str, v: &str) {
    out.push(8);
    nbt_str(out, name);
    nbt_str(out, v);
}

fn write_synthetic_world(folder: &Path, name: &str, data_version: i32) {
    fs::create_dir_all(folder.join("region")).unwrap();
    let mut root = vec![10, 0, 0, 10];
    nbt_str(&mut root, "Data");
    nbt_string(&mut root, "LevelName", name);
    nbt_int(&mut root, "SpawnX", 4);
    nbt_int(&mut root, "SpawnY", 5);
    nbt_int(&mut root, "SpawnZ", 4);
    nbt_int(&mut root, "DataVersion", data_version);
    root.extend([0, 0]);
    let mut gz = GzEncoder::new(Vec::new(), Compression::fast());
    gz.write_all(&root).unwrap();
    fs::write(folder.join("level.dat"), gz.finish().unwrap()).unwrap();

    // palette: 0=air, 1=stone, 2=dirt, 3=grass_block, 4=oak_planks
    let palette = [
        "minecraft:air",
        "minecraft:stone",
        "minecraft:dirt",
        "minecraft:grass_block",
        "minecraft:oak_planks",
    ];
    let mut indices = [0u16; 4096];
    for y in 0..16usize {
        for z in 0..16usize {
            for x in 0..16usize {
                let slot = if y <= 1 {
                    1
                } else if y == 2 {
                    2
                } else if y == 3 {
                    3
                } else if (4..=6).contains(&y) && (2..=6).contains(&x) && (2..=6).contains(&z) {
                    if y == 4 || x == 2 || x == 6 || z == 2 || z == 6 {
                        if y == 4 { 1 } else { 4 }
                    } else {
                        0
                    }
                } else {
                    0
                };
                indices[y * 256 + z * 16 + x] = slot;
            }
        }
    }
    // 4-bit non-spanning packing: 16 entries per i64, 256 longs for 4096 blocks
    let mut longs = vec![0i64; 256];
    for (i, &val) in indices.iter().enumerate() {
        longs[i / 16] |= i64::from(val) << ((i % 16) * 4);
    }

    let mut chunk = vec![10, 0, 0];
    nbt_int(&mut chunk, "DataVersion", data_version);
    nbt_int(&mut chunk, "xPos", 0);
    nbt_int(&mut chunk, "zPos", 0);
    nbt_string(&mut chunk, "Status", "minecraft:full");
    // sections list of 1 compound
    chunk.push(9);
    nbt_str(&mut chunk, "sections");
    chunk.extend([10, 0, 0, 0, 1]);
    chunk.push(1);
    nbt_str(&mut chunk, "Y");
    chunk.push(0);
    chunk.push(10);
    nbt_str(&mut chunk, "block_states");
    chunk.push(9);
    nbt_str(&mut chunk, "palette");
    chunk.push(10);
    chunk.extend_from_slice(&(palette.len() as u32).to_be_bytes());
    for entry in palette {
        nbt_string(&mut chunk, "Name", entry);
        chunk.push(0);
    }
    chunk.push(12);
    nbt_str(&mut chunk, "data");
    chunk.extend_from_slice(&(longs.len() as u32).to_be_bytes());
    for word in longs {
        chunk.extend_from_slice(&word.to_be_bytes());
    }
    chunk.extend([0, 0, 0]);

    let sectors = (chunk.len() + 5).div_ceil(4096);
    let mut region = vec![0u8; (2 + sectors) * 4096];
    let loc = (2u32 << 8) | (sectors as u32);
    region[0..4].copy_from_slice(&loc.to_be_bytes());
    region[8192..8196].copy_from_slice(&((chunk.len() + 1) as u32).to_be_bytes());
    region[8196] = 3; // uncompressed
    region[8197..8197 + chunk.len()].copy_from_slice(&chunk);
    fs::write(folder.join("region/r.0.0.mca"), region).unwrap();
}

// minimal stored ZIP writer for synthetic client archives without extra dev-dependencies
fn write_stored_zip(path: &Path, entries: &[(&str, Vec<u8>)]) {
    let mut out = Vec::new();
    let mut central = Vec::new();
    for (name, data) in entries {
        let offset = out.len() as u32;
        let crc = crc32fast::hash(data);
        let len = data.len() as u32;
        let name_bytes = name.as_bytes();
        // local file header
        out.extend_from_slice(&0x0403_4b50u32.to_le_bytes());
        out.extend_from_slice(&20u16.to_le_bytes()); // version needed
        out.extend_from_slice(&0u16.to_le_bytes()); // flags
        out.extend_from_slice(&0u16.to_le_bytes()); // method: store
        out.extend_from_slice(&0u16.to_le_bytes()); // time
        out.extend_from_slice(&0u16.to_le_bytes()); // date
        out.extend_from_slice(&crc.to_le_bytes());
        out.extend_from_slice(&len.to_le_bytes());
        out.extend_from_slice(&len.to_le_bytes());
        out.extend_from_slice(&(name_bytes.len() as u16).to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(name_bytes);
        out.extend_from_slice(data);

        // central directory header
        central.extend_from_slice(&0x0201_4b50u32.to_le_bytes());
        central.extend_from_slice(&20u16.to_le_bytes());
        central.extend_from_slice(&20u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&crc.to_le_bytes());
        central.extend_from_slice(&len.to_le_bytes());
        central.extend_from_slice(&len.to_le_bytes());
        central.extend_from_slice(&(name_bytes.len() as u16).to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u32.to_le_bytes());
        central.extend_from_slice(&offset.to_le_bytes());
        central.extend_from_slice(name_bytes);
    }
    let cd_offset = out.len() as u32;
    let cd_size = central.len() as u32;
    out.extend_from_slice(&central);
    out.extend_from_slice(&0x0605_4b50u32.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&(entries.len() as u16).to_le_bytes());
    out.extend_from_slice(&(entries.len() as u16).to_le_bytes());
    out.extend_from_slice(&cd_size.to_le_bytes());
    out.extend_from_slice(&cd_offset.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    fs::write(path, out).unwrap();
}

fn solid_png(rgba: [u8; 4]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut enc = png::Encoder::new(&mut out, 16, 16);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    let mut writer = enc.write_header().unwrap();
    let mut buf = Vec::with_capacity(16 * 16 * 4);
    for _ in 0..256 {
        buf.extend_from_slice(&rgba);
    }
    writer.write_image_data(&buf).unwrap();
    writer.finish().unwrap();
    out
}

pub(crate) fn write_synthetic_jar_clean(path: &Path, release: &str, data_version: i32) {
    let cube = serde_json::to_vec(&json!({
        "textures": {"all": "block/stone"},
        "elements": [{
            "from": [0, 0, 0],
            "to": [16, 16, 16],
            "faces": {
                "north": {"texture": "#all", "cullface": "north"},
                "south": {"texture": "#all", "cullface": "south"},
                "east": {"texture": "#all", "cullface": "east"},
                "west": {"texture": "#all", "cullface": "west"},
                "down": {"texture": "#all", "cullface": "down"},
                "up": {"texture": "#all", "cullface": "up"}
            }
        }]
    }))
    .unwrap();
    let bs =
        serde_json::to_vec(&json!({"variants": {"": {"model": "minecraft:block/stone"}}})).unwrap();
    let item = serde_json::to_vec(&json!({"parent": "minecraft:block/stone"})).unwrap();
    let mut entries: Vec<(String, Vec<u8>)> = vec![
        (
            "version.json".into(),
            serde_json::to_vec(&json!({"id": release, "world_version": data_version})).unwrap(),
        ),
        (
            "assets/minecraft/lang/en_us.json".into(),
            serde_json::to_vec(&json!({
                "block.minecraft.stone": "Stone",
                "block.minecraft.dirt": "Dirt",
                "block.minecraft.grass_block": "Grass Block",
                "block.minecraft.oak_planks": "Oak Planks",
                "block.minecraft.cobblestone": "Cobblestone",
                "block.minecraft.oak_log": "Oak Log",
                "item.minecraft.coal": "Coal"
            }))
            .unwrap(),
        ),
        (
            "assets/minecraft/textures/block/stone.png".into(),
            solid_png([128, 128, 128, 255]),
        ),
        ("assets/minecraft/models/block/stone.json".into(), cube),
        (
            "data/minecraft/recipe/stone.json".into(),
            serde_json::to_vec(&json!({
                "type": "minecraft:smelting",
                "ingredient": {"item": "minecraft:cobblestone"},
                "result": {"id": "minecraft:stone", "count": 1}
            }))
            .unwrap(),
        ),
        (
            "data/minecraft/recipe/oak_planks.json".into(),
            serde_json::to_vec(&json!({
                "type": "minecraft:crafting_shapeless",
                "ingredients": [{"item": "minecraft:oak_log"}],
                "result": {"id": "minecraft:oak_planks", "count": 4}
            }))
            .unwrap(),
        ),
    ];
    for id in ["stone", "dirt", "grass_block", "oak_planks"] {
        entries.push((
            format!("assets/minecraft/blockstates/{id}.json"),
            bs.clone(),
        ));
    }
    for id in [
        "stone",
        "dirt",
        "grass_block",
        "oak_planks",
        "cobblestone",
        "oak_log",
        "coal",
    ] {
        entries.push((
            format!("assets/minecraft/models/item/{id}.json"),
            item.clone(),
        ));
    }
    let refs: Vec<(&str, Vec<u8>)> = entries
        .iter()
        .map(|(k, v)| (k.as_str(), v.clone()))
        .collect();
    write_stored_zip(path, &refs);
}

async fn test_router(dir: &Path, world: Option<&Path>, jar: Option<&Path>) -> Router {
    let assets = dir.join("assets");
    fs::create_dir_all(&assets).unwrap();
    for name in ASSETS {
        fs::write(assets.join(name), "fixture").unwrap();
    }
    let pool = open_database(dir).await.unwrap();
    let inputs = super::Inputs {
        world: world.map(Path::to_path_buf),
        jar: jar.map(Path::to_path_buf),
        ..Default::default()
    };
    app(pool, &assets, dir, inputs, crate::Access::development()).unwrap()
}

#[test]
fn losing_the_desktop_page_cancels_pending_work_and_releases_all_four_slots() {
    let session = super::WorldSession::default();
    let register = || super::register(&session.0, Opening::Picking, Default::default());
    let first = (0..4).map(|_| register().unwrap()).collect::<Vec<_>>();
    assert!(register().is_err());
    session.clone().cancel_all();
    for (id, job) in first {
        assert!(job.check().is_err());
        assert!(super::lookup(&session.0, &id).is_err());
        assert!(register().is_ok());
    }
}

fn local_request(method: Method, uri: &str, body: Body, content_type: Option<&str>) -> Request {
    let mut builder = Request::builder()
        .method(method.clone())
        .uri(uri)
        .header(header::HOST, ADDRESS.to_string());
    if !method.is_safe() {
        builder = builder.header(header::ORIGIN, format!("http://{ADDRESS}"));
    }
    if let Some(ct) = content_type {
        builder = builder.header(header::CONTENT_TYPE, ct);
    }
    builder.body(body).unwrap()
}

async fn send(
    router: &Router,
    method: Method,
    uri: &str,
    body: Body,
    content_type: Option<&str>,
) -> (StatusCode, Vec<u8>, axum::http::HeaderMap) {
    let resp = router
        .clone()
        .oneshot(local_request(method, uri, body, content_type))
        .await
        .unwrap();
    let status = resp.status();
    let headers = resp.headers().clone();
    let bytes = to_bytes(resp.into_body(), 16 * 1024 * 1024).await.unwrap();
    (status, bytes.to_vec(), headers)
}

async fn get_json<T: DeserializeOwned>(router: &Router, uri: &str) -> (StatusCode, Option<T>) {
    let (status, bytes, _) = send(router, Method::GET, uri, Body::empty(), None).await;
    if status.is_success() {
        (status, Some(serde_json::from_slice(&bytes).unwrap()))
    } else {
        (status, None)
    }
}

// Always read the status once after the deadline if the runner paused between polls.
const POLL_TIMEOUT: Duration = Duration::from_secs(10);

async fn poll_world(router: &Router, id: &str) -> Opening {
    let deadline = Instant::now() + POLL_TIMEOUT;
    loop {
        let last_poll = Instant::now() >= deadline;
        let (status, body) = get_json::<Opening>(router, &format!("/api/worlds/{id}")).await;
        assert_eq!(status, StatusCode::OK);
        let state = body.unwrap();
        if !matches!(state, Opening::Picking | Opening::Indexing(_)) {
            return state;
        }
        if last_poll {
            break;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("world import timed out");
}

async fn poll_game(router: &Router, version: i32) -> GameStatus {
    let deadline = Instant::now() + POLL_TIMEOUT;
    loop {
        let last_poll = Instant::now() >= deadline;
        let (status, body) =
            get_json::<GameStatus>(router, &format!("/api/java/{version}/game")).await;
        assert_eq!(status, StatusCode::OK);
        let state = body.unwrap();
        if !matches!(state, GameStatus::Choosing | GameStatus::Reading(_)) {
            return state;
        }
        if last_poll {
            break;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("game import timed out");
}

async fn poll_crop(router: &Router, world: &str, rev: u32) -> CropStatus {
    let deadline = Instant::now() + POLL_TIMEOUT;
    loop {
        let last_poll = Instant::now() >= deadline;
        let (status, body) =
            get_json::<CropStatus>(router, &format!("/api/worlds/{world}/crops/{rev}")).await;
        assert_eq!(status, StatusCode::OK);
        let state = body.unwrap();
        if !matches!(state, CropStatus::Reading(_)) {
            return state;
        }
        if last_poll {
            break;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("crop timed out");
}

async fn poll_terrain(router: &Router, world: &str, rev: u32, pass: u32) -> DetectionStatus {
    let deadline = Instant::now() + POLL_TIMEOUT;
    loop {
        let last_poll = Instant::now() >= deadline;
        let (status, body) = get_json::<DetectionStatus>(
            router,
            &format!("/api/worlds/{world}/crops/{rev}/terrain/{pass}"),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let state = body.unwrap();
        if !matches!(state, DetectionStatus::Running(_)) {
            return state;
        }
        if last_poll {
            break;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("terrain detection timed out");
}

#[test]
fn height_scan_stops_on_disconnect_and_reports_only_live_read_errors() {
    use super::heights::{ScanError, read_tile};
    use std::sync::Arc;

    let dir = tempfile::tempdir().unwrap();
    write_synthetic_world(dir.path(), "Height Test", 3953);
    let (_, job) = super::register(
        &super::Jobs::default(),
        Opening::Picking,
        Default::default(),
    )
    .unwrap();
    job.import(dir.path().to_owned()).unwrap();
    let source = job.source.lock().unwrap().clone().unwrap();
    let request = Arc::new(());
    let active = Arc::downgrade(&request);
    let tile = Bounds::from_corners([0, 0], [15, 15], 0, 15);
    let missing = Bounds::from_corners([16, 0], [31, 15], 0, 15);
    let read = |area| read_tile(&source, 0, area, &job, &active);

    assert_eq!(read(tile).unwrap().bounds, tile);
    assert!(matches!(read(missing), Err(ScanError::Read(_))));
    // the same readable tile must stop at the next progress check after a disconnect
    drop(request);
    assert!(matches!(read(tile), Err(ScanError::Disconnected)));
}

#[tokio::test]
async fn world_import_tiles_heights_refresh_and_capacity_limit() {
    let temp = tempfile::tempdir().unwrap();
    let world_dir = temp.path().join("world");
    write_synthetic_world(&world_dir, "Harbor Test", 3953);
    let router = test_router(&temp.path().join("db"), Some(&world_dir), None).await;

    let (st, id_bytes, _) = send(&router, Method::POST, "/api/worlds", Body::empty(), None).await;
    assert_eq!(st, StatusCode::OK);
    let id = String::from_utf8(id_bytes).unwrap();
    let Opening::Worlds(worlds, warnings) = poll_world(&router, &id).await else {
        panic!("expected world list");
    };
    assert_eq!(worlds.len(), 1);
    assert_eq!(worlds[0].name, "Harbor Test");
    assert_eq!(worlds[0].version, JavaVersion::V1_21);
    assert!(warnings.is_empty());

    // tile fetch, invalid index, and region cache refresh
    let (st, tile, _) = send(
        &router,
        Method::GET,
        &format!("/api/worlds/{id}/0/tiles/0/0"),
        Body::empty(),
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert!(!tile.is_empty());

    let (st, _, _) = send(
        &router,
        Method::GET,
        &format!("/api/worlds/{id}/0/tiles/999999/0"),
        Body::empty(),
        None,
    )
    .await;
    assert_eq!(st, StatusCode::UNPROCESSABLE_ENTITY);

    let (st, _, _) = send(
        &router,
        Method::POST,
        &format!("/api/worlds/{id}/0/refresh"),
        Body::empty(),
        None,
    )
    .await;
    assert_eq!(st, StatusCode::NO_CONTENT);

    // height suggestions for rectangle and polygon footprints
    let bounds = Bounds::from_corners([0, 0], [10, 10], 0, 15);
    let (st, bytes, _) = send(
        &router,
        Method::POST,
        &format!("/api/worlds/{id}/0/heights"),
        Body::from(serde_json::to_vec(&(bounds, Vec::<[i32; 2]>::new())).unwrap()),
        Some("application/json"),
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    // most columns end in grass at y=3 and the plank walls reach y=6
    assert_eq!(serde_json::from_slice::<[i32; 2]>(&bytes).unwrap(), [3, 6]);

    let poly = vec![[1, 1], [9, 1], [9, 9], [1, 9]];
    let poly_bounds = Bounds::from_corners([1, 1], [9, 9], 0, 15);
    let (st, bytes, _) = send(
        &router,
        Method::POST,
        &format!("/api/worlds/{id}/0/heights"),
        Body::from(serde_json::to_vec(&(poly_bounds, poly)).unwrap()),
        Some("application/json"),
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(serde_json::from_slice::<[i32; 2]>(&bytes).unwrap(), [3, 6]);

    // an ungenerated chunk calls for manual entry, without exposing a server error
    let missing = Bounds::from_corners([16, 0], [31, 15], 0, 15);
    let (st, bytes, _) = send(
        &router,
        Method::POST,
        &format!("/api/worlds/{id}/0/heights"),
        Body::from(serde_json::to_vec(&(missing, Vec::<[i32; 2]>::new())).unwrap()),
        Some("application/json"),
    )
    .await;
    assert_eq!(st, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        bytes,
        b"Could not read the ground here. Adjust the outline or enter heights."
    );

    // invalid world index and unknown job return 409 / 404
    let (st, _, _) = send(
        &router,
        Method::POST,
        &format!("/api/worlds/{id}/5/heights"),
        Body::from(serde_json::to_vec(&(bounds, Vec::<[i32; 2]>::new())).unwrap()),
        Some("application/json"),
    )
    .await;
    assert_eq!(st, StatusCode::CONFLICT);
    let (st, _, _) = send(
        &router,
        Method::POST,
        "/api/worlds/missing/0/heights",
        Body::from(serde_json::to_vec(&(bounds, Vec::<[i32; 2]>::new())).unwrap()),
        Some("application/json"),
    )
    .await;
    assert_eq!(st, StatusCode::NOT_FOUND);

    // capacity limit: 4 concurrent worlds max, 5th returns 429
    let mut extra_ids = Vec::new();
    for _ in 0..3 {
        let (st, b, _) = send(&router, Method::POST, "/api/worlds", Body::empty(), None).await;
        assert_eq!(st, StatusCode::OK);
        let eid = String::from_utf8(b).unwrap();
        assert!(matches!(
            poll_world(&router, &eid).await,
            Opening::Worlds(..)
        ));
        extra_ids.push(eid);
    }
    let (st, _, _) = send(&router, Method::POST, "/api/worlds", Body::empty(), None).await;
    assert_eq!(st, StatusCode::TOO_MANY_REQUESTS);

    for eid in extra_ids.into_iter().chain(std::iter::once(id.clone())) {
        let (st, _, _) = send(
            &router,
            Method::DELETE,
            &format!("/api/worlds/{eid}"),
            Body::empty(),
            None,
        )
        .await;
        assert_eq!(st, StatusCode::NO_CONTENT);
    }
    let (st, _) = get_json::<Opening>(&router, &format!("/api/worlds/{id}")).await;
    assert_eq!(st, StatusCode::NOT_FOUND);

    // failed import on missing path reports Opening::Failed
    fs::rename(&world_dir, temp.path().join("moved")).unwrap();
    let (st, b, _) = send(&router, Method::POST, "/api/worlds", Body::empty(), None).await;
    assert_eq!(st, StatusCode::OK);
    let fail_id = String::from_utf8(b).unwrap();
    assert!(matches!(
        poll_world(&router, &fail_id).await,
        Opening::Failed(_)
    ));
}

#[tokio::test]
async fn game_cache_import_mismatch_icons_cold_reload_and_corruption() {
    let temp = tempfile::tempdir().unwrap();
    let db = temp.path().join("db");
    let jar = temp.path().join("client.jar");
    write_synthetic_jar_clean(&jar, "1.21.1", 3955);
    let router = test_router(&db, None, Some(&jar)).await;

    // initially missing, icons returns 409
    let (st, state) = get_json::<GameStatus>(&router, "/api/java/3953/game").await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(state, Some(GameStatus::Missing));

    let (st, _, _) = send(
        &router,
        Method::POST,
        "/api/java/3953/game/icons",
        Body::from(serde_json::to_vec(&vec!["stone"]).unwrap()),
        Some("application/json"),
    )
    .await;
    assert_eq!(st, StatusCode::CONFLICT);

    // version mismatch fails cleanly without creating a cache file
    {
        let (st, _, _) = send(
            &router,
            Method::POST,
            "/api/java/3953/game",
            Body::empty(),
            None,
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        let failed = poll_game(&router, 3953).await;
        assert!(matches!(failed, GameStatus::Failed(_)), "got {failed:?}");
        assert!(!db.join("cache/java-3953-v1.pack").exists());
    }

    // valid client JAR loads, writes cache, serves icons, and idempotently handles repeat POST/DELETE
    {
        write_synthetic_jar_clean(&jar, "1.21", 3953);
        let (st, id_bytes, _) = send(
            &router,
            Method::POST,
            "/api/java/3953/game",
            Body::empty(),
            None,
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        let attempt = String::from_utf8(id_bytes).unwrap();
        assert_eq!(poll_game(&router, 3953).await, GameStatus::Ready);
        assert!(db.join("cache/java-3953-v1.pack").is_file());

        let (st, _, _) = send(
            &router,
            Method::POST,
            "/api/java/3953/game",
            Body::empty(),
            None,
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        let (st, _, _) = send(
            &router,
            Method::DELETE,
            &format!("/api/java/3953/game/{attempt}"),
            Body::empty(),
            None,
        )
        .await;
        assert_eq!(st, StatusCode::NO_CONTENT);
    }

    let (st, icon_bytes, _) = send(
        &router,
        Method::POST,
        "/api/java/3953/game/icons",
        Body::from(serde_json::to_vec(&vec!["stone", "oak_planks"]).unwrap()),
        Some("application/json"),
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    let icons = Models::icons(&icon_bytes, 2).unwrap();
    assert_eq!(icons.states.len(), 2);

    // cold server restart opens persisted cache without BLUECRAFTING_JAR
    fs::remove_file(jar).unwrap();
    let restarted = test_router(&db, None, None).await;
    let (st, state) = get_json::<GameStatus>(&restarted, "/api/java/3953/game").await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(state, Some(GameStatus::Ready));

    // corrupting the cache file causes a clean Failed status on cold open
    fs::write(db.join("cache/java-3953-v1.pack"), b"corrupt-cache").unwrap();
    let broken = test_router(&db, None, None).await;
    let (st, state) = get_json::<GameStatus>(&broken, "/api/java/3953/game").await;
    assert_eq!(st, StatusCode::OK);
    assert!(matches!(state, Some(GameStatus::Failed(_))));
}

#[tokio::test]
async fn crop_terrain_models_materials_save_rename_reopen_and_delete() {
    let temp = tempfile::tempdir().unwrap();
    let db = temp.path().join("db");
    let world_dir = temp.path().join("world");
    let jar_ok = temp.path().join("1.21.jar");
    write_synthetic_world(&world_dir, "Cottage", 3953);
    write_synthetic_jar_clean(&jar_ok, "1.21", 3953);

    let router = test_router(&db, Some(&world_dir), Some(&jar_ok)).await;

    // open world and import client JAR
    let (st, id_bytes, _) = send(&router, Method::POST, "/api/worlds", Body::empty(), None).await;
    assert_eq!(st, StatusCode::OK);
    let world_id = String::from_utf8(id_bytes).unwrap();
    assert!(matches!(
        poll_world(&router, &world_id).await,
        Opening::Worlds(..)
    ));

    let (st, _, _) = send(
        &router,
        Method::POST,
        "/api/java/3953/game",
        Body::empty(),
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(poll_game(&router, 3953).await, GameStatus::Ready);

    // invalid crop bounds rejected with 422
    let bad_bounds = Bounds {
        min: [5, 5, 5],
        max: [1, 1, 1],
    };
    let (st, _, _) = send(
        &router,
        Method::POST,
        &format!("/api/worlds/{world_id}/crops/1"),
        Body::from(serde_json::to_vec(&(0usize, bad_bounds, Vec::<[i32; 2]>::new())).unwrap()),
        Some("application/json"),
    )
    .await;
    assert_eq!(st, StatusCode::UNPROCESSABLE_ENTITY);

    // valid polygon crop succeeds
    let bounds = Bounds::from_corners([1, 1], [7, 7], 0, 7);
    let poly = vec![[1, 1], [7, 1], [7, 7], [1, 7]];
    let (st, _, _) = send(
        &router,
        Method::POST,
        &format!("/api/worlds/{world_id}/crops/1"),
        Body::from(serde_json::to_vec(&(0usize, bounds, poly)).unwrap()),
        Some("application/json"),
    )
    .await;
    assert_eq!(st, StatusCode::ACCEPTED);
    assert_eq!(poll_crop(&router, &world_id, 1).await, CropStatus::Ready);

    // stale revision rejected with 409
    let (st, _, _) = send(
        &router,
        Method::POST,
        &format!("/api/worlds/{world_id}/crops/1"),
        Body::from(serde_json::to_vec(&(0usize, bounds, Vec::<[i32; 2]>::new())).unwrap()),
        Some("application/json"),
    )
    .await;
    assert_eq!(st, StatusCode::CONFLICT);
    let (st, _) = get_json::<CropStatus>(&router, &format!("/api/worlds/{world_id}/crops/9")).await;
    assert_eq!(st, StatusCode::CONFLICT);

    // fetch data, selection, models, and materials
    let (st, vol_bytes, _) = send(
        &router,
        Method::GET,
        &format!("/api/worlds/{world_id}/crops/1/data"),
        Body::empty(),
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    let volume = Volume::decode(&vol_bytes).unwrap();
    assert_eq!(volume.bounds, bounds);

    let (st, sel_bytes, _) = send(
        &router,
        Method::GET,
        &format!("/api/worlds/{world_id}/crops/1/selection"),
        Body::empty(),
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    let initial_sel = Selection::decode(sel_bytes, &volume).unwrap();

    let (st, model_bytes, headers) = send(
        &router,
        Method::GET,
        &format!("/api/worlds/{world_id}/crops/1/models"),
        Body::empty(),
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert!(headers.contains_key("x-bluecrafting-assets"));
    let decoded_models = Models::decode(&model_bytes, &volume).unwrap();
    assert_eq!(decoded_models.states.len(), volume.palette.len());

    let (st, mat_bytes, _) = send(
        &router,
        Method::POST,
        &format!("/api/worlds/{world_id}/crops/1/materials"),
        Body::from(serde_json::to_vec(&MaterialRequest::default()).unwrap()),
        Some("application/json"),
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    let report: Materials = serde_json::from_slice(&mat_bytes).unwrap();
    let planks = report.items.iter().find(|r| r.id == "oak_planks").unwrap();
    assert_eq!(planks.total, 32);

    // terrain detection pass: start, poll, consume result once, reject second read, cancel pass 2
    let (st, _, _) = send(
        &router,
        Method::POST,
        &format!("/api/worlds/{world_id}/crops/1/terrain/1"),
        Body::from(serde_json::to_vec(&0u32).unwrap()),
        Some("application/json"),
    )
    .await;
    assert_eq!(st, StatusCode::ACCEPTED);
    assert_eq!(
        poll_terrain(&router, &world_id, 1, 1).await,
        DetectionStatus::Ready
    );

    let (st, prop_bytes, _) = send(
        &router,
        Method::GET,
        &format!("/api/worlds/{world_id}/crops/1/terrain/1/result"),
        Body::empty(),
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    let proposal = Selection::decode(prop_bytes, &volume).unwrap();
    assert!(proposal.assessed());

    // consuming result twice returns 409
    let (st, _, _) = send(
        &router,
        Method::GET,
        &format!("/api/worlds/{world_id}/crops/1/terrain/1/result"),
        Body::empty(),
        None,
    )
    .await;
    assert_eq!(st, StatusCode::CONFLICT);

    // cancel pass 2 before POST so starting pass 2 returns 409
    let (st, _, _) = send(
        &router,
        Method::DELETE,
        &format!("/api/worlds/{world_id}/crops/1/terrain/2"),
        Body::empty(),
        None,
    )
    .await;
    assert_eq!(st, StatusCode::NO_CONTENT);
    let (st, _, _) = send(
        &router,
        Method::POST,
        &format!("/api/worlds/{world_id}/crops/1/terrain/2"),
        Body::from(serde_json::to_vec(&0u32).unwrap()),
        Some("application/json"),
    )
    .await;
    assert_eq!(st, StatusCode::CONFLICT);

    // apply selection edit sequence 1, reject footprint change (422) and duplicate sequence (409)
    let mut updated = initial_sel.clone();
    updated.apply_suggestions(&proposal).unwrap();
    let (st, _, _) = send(
        &router,
        Method::POST,
        &format!("/api/worlds/{world_id}/crops/1/selection/1"),
        Body::from(updated.bytes().to_vec()),
        None,
    )
    .await;
    assert_eq!(st, StatusCode::NO_CONTENT);

    let (st, _, _) = send(
        &router,
        Method::POST,
        &format!("/api/worlds/{world_id}/crops/1/selection/1"),
        Body::from(updated.bytes().to_vec()),
        None,
    )
    .await;
    assert_eq!(st, StatusCode::CONFLICT);

    let mut bad_fp = updated.clone();
    bad_fp.set_suggestion(0, blueprint::Class::Unassessed, true);
    let (st, _, _) = send(
        &router,
        Method::POST,
        &format!("/api/worlds/{world_id}/crops/1/selection/2"),
        Body::from(bad_fp.bytes().to_vec()),
        None,
    )
    .await;
    assert_eq!(st, StatusCode::UNPROCESSABLE_ENTITY);

    // save with invalid thumbnail rejected (400), then save with valid thumbnail
    let bad_thumb_req = SaveRequest {
        name: "Cottage".into(),
        selection: 1,
        token: None,
        copy: false,
        thumbnail: Some("not-valid-size".into()),
    };
    let (st, _, _) = send(
        &router,
        Method::POST,
        &format!("/api/worlds/{world_id}/crops/1/save"),
        Body::from(serde_json::to_vec(&bad_thumb_req).unwrap()),
        Some("application/json"),
    )
    .await;
    assert_eq!(st, StatusCode::BAD_REQUEST);

    let raw_rgba = vec![0x44u8; (THUMBNAIL[0] * THUMBNAIL[1] * 4) as usize];
    let thumb_b64 = STANDARD.encode(&raw_rgba);
    let save_req = SaveRequest {
        name: "Cottage".into(),
        selection: 1,
        token: None,
        copy: false,
        thumbnail: Some(thumb_b64),
    };
    let (st, saved_bytes, _) = send(
        &router,
        Method::POST,
        &format!("/api/worlds/{world_id}/crops/1/save"),
        Body::from(serde_json::to_vec(&save_req).unwrap()),
        Some("application/json"),
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    let saved: Saved = serde_json::from_slice(&saved_bytes).unwrap();
    assert_eq!(saved.name, "Cottage");

    // list builds and fetch PNG thumbnail
    let (st, cards) = get_json::<Vec<Card>>(&router, "/api/builds").await;
    assert_eq!(st, StatusCode::OK);
    let cards = cards.unwrap();
    assert_eq!(cards.len(), 1);
    assert!(cards[0].thumbnail);
    assert!(cards[0].warning.is_none());

    let (st, png_bytes, hdrs) = send(
        &router,
        Method::GET,
        &format!("/api/builds/{}/{}/thumbnail", saved.id, saved.token),
        Body::empty(),
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(hdrs[header::CONTENT_TYPE], "image/png");
    assert!(png_bytes.starts_with(b"\x89PNG\r\n\x1a\n"));

    // rename with active job handle, then without job handle, and reject stale token
    let (st, ren_bytes, _) = send(
        &router,
        Method::POST,
        &format!("/api/builds/{}/rename", saved.id),
        Body::from(
            serde_json::to_vec(&Rename {
                token: saved.token.clone(),
                name: "Stone Cottage".into(),
                job: Some(world_id.clone()),
            })
            .unwrap(),
        ),
        Some("application/json"),
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    let renamed: Saved = serde_json::from_slice(&ren_bytes).unwrap();
    assert_eq!(renamed.name, "Stone Cottage");

    let (st, _, _) = send(
        &router,
        Method::POST,
        &format!("/api/builds/{}/rename", saved.id),
        Body::from(
            serde_json::to_vec(&Rename {
                token: saved.token.clone(),
                name: "Stale".into(),
                job: Some(world_id.clone()),
            })
            .unwrap(),
        ),
        Some("application/json"),
    )
    .await;
    assert_eq!(st, StatusCode::CONFLICT);

    // save as copy creates a second build, then delete the copy
    let copy_req = SaveRequest {
        name: "Cottage Copy".into(),
        selection: 1,
        token: Some(renamed.token.clone()),
        copy: true,
        thumbnail: None,
    };
    let (st, copy_bytes, _) = send(
        &router,
        Method::POST,
        &format!("/api/worlds/{world_id}/crops/1/save"),
        Body::from(serde_json::to_vec(&copy_req).unwrap()),
        Some("application/json"),
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    let copy: Saved = serde_json::from_slice(&copy_bytes).unwrap();
    assert_ne!(copy.id, renamed.id);

    let (st, ren_no_job, _) = send(
        &router,
        Method::POST,
        &format!("/api/builds/{}/rename", copy.id),
        Body::from(
            serde_json::to_vec(&Rename {
                token: copy.token.clone(),
                name: "Renamed Copy".into(),
                job: None,
            })
            .unwrap(),
        ),
        Some("application/json"),
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    let copy: Saved = serde_json::from_slice(&ren_no_job).unwrap();

    let (st, _, _) = send(
        &router,
        Method::DELETE,
        &format!("/api/builds/{}/{}", copy.id, copy.token),
        Body::empty(),
        None,
    )
    .await;
    assert_eq!(st, StatusCode::NO_CONTENT);

    // create revision 2, then verify stale revision 1 is rejected on data, models, materials and selection
    let (st, _, _) = send(
        &router,
        Method::POST,
        &format!("/api/worlds/{world_id}/crops/2"),
        Body::from(serde_json::to_vec(&(0usize, bounds, Vec::<[i32; 2]>::new())).unwrap()),
        Some("application/json"),
    )
    .await;
    assert_eq!(st, StatusCode::ACCEPTED);
    assert_eq!(poll_crop(&router, &world_id, 2).await, CropStatus::Ready);

    for (method, suffix, body, ct) in [
        (Method::GET, "data", Body::empty(), None),
        (Method::GET, "models", Body::empty(), None),
        (Method::GET, "selection", Body::empty(), None),
        (
            Method::POST,
            "materials",
            Body::from(serde_json::to_vec(&MaterialRequest::default()).unwrap()),
            Some("application/json"),
        ),
    ] {
        let (st, _, _) = send(
            &router,
            method,
            &format!("/api/worlds/{world_id}/crops/1/{suffix}"),
            body,
            ct,
        )
        .await;
        assert_eq!(
            st,
            StatusCode::CONFLICT,
            "stale revision 1 accepted on /{suffix}"
        );
    }

    // cancel crop 2 and delete world, remove original world + jar, then reopen saved build offline
    let (st, _, _) = send(
        &router,
        Method::DELETE,
        &format!("/api/worlds/{world_id}/crops/2"),
        Body::empty(),
        None,
    )
    .await;
    assert_eq!(st, StatusCode::NO_CONTENT);
    let (st, _, _) = send(
        &router,
        Method::GET,
        &format!("/api/worlds/{world_id}/crops/2/data"),
        Body::empty(),
        None,
    )
    .await;
    assert_eq!(st, StatusCode::CONFLICT);
    let (st, _, _) = send(
        &router,
        Method::DELETE,
        &format!("/api/worlds/{world_id}"),
        Body::empty(),
        None,
    )
    .await;
    assert_eq!(st, StatusCode::NO_CONTENT);

    fs::remove_dir_all(&world_dir).unwrap();
    fs::remove_file(&jar_ok).unwrap();

    let offline_router = test_router(&db, None, None).await;
    let (st, open_bytes, _) = send(
        &offline_router,
        Method::POST,
        &format!("/api/builds/{}/open", renamed.id),
        Body::empty(),
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    let opened: OpenBuild = serde_json::from_slice(&open_bytes).unwrap();
    assert_eq!(opened.saved.id, renamed.id);
    assert_eq!(opened.version, JavaVersion::V1_21);

    let (st, reopened_vol, _) = send(
        &offline_router,
        Method::GET,
        &format!("/api/worlds/{}/crops/1/data", opened.job),
        Body::empty(),
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(Volume::decode(&reopened_vol).unwrap(), volume);

    let (st, reopened_mat, _) = send(
        &offline_router,
        Method::POST,
        &format!("/api/worlds/{}/crops/1/materials", opened.job),
        Body::from(serde_json::to_vec(&MaterialRequest::default()).unwrap()),
        Some("application/json"),
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    let reopened_report: Materials = serde_json::from_slice(&reopened_mat).unwrap();
    assert_eq!(
        reopened_report
            .items
            .iter()
            .find(|r| r.id == "oak_planks")
            .unwrap()
            .total,
        32
    );
}
