use super::*;
use axum::{
    Extension, Json, Router,
    extract::Path as RoutePath,
    http::header,
    response::{IntoResponse, Response},
    routing::{delete, get},
};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use blueprint::{Card, THUMBNAIL};

pub(crate) fn routes() -> Router {
    Router::new()
        .route("/api/builds", get(list))
        .route("/api/builds/{id}/{token}", delete(remove))
        .route("/api/builds/{id}/{token}/thumbnail", get(image))
}

// accept a fixed number of pixels, never arbitrary file bytes or an unbounded image
pub(super) fn picture(pixels: &str) -> Reply<Vec<u8>> {
    const BAD: Error = (StatusCode::BAD_REQUEST, "Invalid thumbnail.");
    let [width, height] = THUMBNAIL;
    let data = STANDARD.decode(pixels).map_err(|_| BAD)?;
    if data.len() != (width * height * 4) as usize {
        return Err(BAD);
    }
    encode(&data)
}

pub(super) fn imported_picture(bytes: Vec<u8>) -> Option<Vec<u8>> {
    let mut reader = png::Decoder::new(std::io::Cursor::new(bytes))
        .read_info()
        .ok()?;
    let info = reader.info();
    if [info.width, info.height] != THUMBNAIL
        || info.color_type != png::ColorType::Rgba
        || info.bit_depth != png::BitDepth::Eight
        || info.animation_control.is_some()
    {
        return None;
    }
    let mut pixels = vec![0; reader.output_buffer_size()?];
    reader.next_frame(&mut pixels).ok()?;
    encode(&pixels).ok()
}

fn encode(data: &[u8]) -> Reply<Vec<u8>> {
    let [width, height] = THUMBNAIL;
    let mut png = Vec::new();
    let mut encoder = png::Encoder::new(&mut png, width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_compression(png::Compression::Fast);
    let mut writer = encoder.write_header().map_err(|_| WRITE)?;
    writer.write_image_data(data).map_err(|_| WRITE)?;
    writer.finish().map_err(|_| WRITE)?;
    Ok(png)
}

async fn image(
    Extension(library): Extension<Library>,
    RoutePath((id, token)): RoutePath<(String, String)>,
) -> Reply<Response> {
    let bytes = sqlx::query_scalar::<_, Vec<u8>>(
        "SELECT thumbnail FROM builds WHERE id=? AND token=? AND thumbnail IS NOT NULL",
    )
    .bind(id)
    .bind(token)
    .fetch_optional(&library.pool)
    .await
    .map_err(db_error(BUSY))?
    .ok_or((StatusCode::NOT_FOUND, "Thumbnail unavailable."))?;
    Ok(([(header::CONTENT_TYPE, "image/png")], bytes).into_response())
}

async fn remove(
    Extension(library): Extension<Library>,
    RoutePath((id, token)): RoutePath<(String, String)>,
) -> Reply<StatusCode> {
    library.delete(&id, &token).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn list(Extension(library): Extension<Library>) -> Reply<Response> {
    // a replacement page needs the result of the copy, never a stale list
    if library.import.running() {
        return Ok(StatusCode::ACCEPTED.into_response());
    }
    library
        .cards()
        .await
        .map(|cards| Json(cards).into_response())
}

impl Library {
    pub(super) async fn cards(&self) -> Reply<Vec<Card>> {
        let permit = crate::worlds::WORKERS.acquire().await.map_err(|_| BUSY)?;
        let _read = self.revisions.read().await;
        let rows = sqlx::query(
            "SELECT id,token,name,width,height,depth,revision,checksum,
             thumbnail IS NOT NULL AS picture FROM builds ORDER BY updated DESC, id",
        )
        .fetch_all(&self.pool)
        .await
        .map_err(db_error(BUSY))?;
        let dir = self.dir.clone();
        spawn_blocking(move || {
            let _permit = permit;
            rows.into_iter()
                .map(|row| {
                    let record = Record::read(&row).map_err(db_error(BUSY))?;
                    let thumbnail = row.try_get("picture").map_err(db_error(BUSY))?;
                    // check the file and both checksums without decompressing every crop
                    let warning = format::path(&dir, &record.revision)
                        .and_then(|file| format::read(&file, record.checksum))
                        .err()
                        .map(|error| {
                            if error.to_string() == format::UNSUPPORTED {
                                "Incompatible file version"
                            } else {
                                "This file is damaged or missing"
                            }
                            .to_string()
                        });
                    Ok(Card {
                        saved: record.saved,
                        thumbnail,
                        warning,
                    })
                })
                .collect()
        })
        .await
        .map_err(|_| BUSY)?
    }
}
