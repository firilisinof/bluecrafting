use base64::{Engine as _, engine::general_purpose::STANDARD};

pub fn png(width: u32, height: u32, rgba: &[u8]) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_compression(png::Compression::Fastest);
    let mut writer = encoder
        .write_header()
        .map_err(|_| "Cannot start the picture.")?;
    writer
        .write_image_data(rgba)
        .map_err(|_| "Cannot prepare this picture.")?;
    writer.finish().map_err(|_| "Cannot finish the picture.")?;
    Ok(out)
}

pub fn data_url(data: &[u8]) -> String {
    format!("data:image/png;base64,{}", STANDARD.encode(data))
}
