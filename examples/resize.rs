use image::{codecs::jpeg::JpegEncoder, DynamicImage, ImageReader, RgbImage};
use magic_kernel::{magic_resize, ImageF64, Version};

pub fn main() {
    let image = ImageReader::open("example.jpg").unwrap().decode().unwrap();
    let resized = magic_resize(
        &convert_from_image_rs(image),
        Version::MagicKernelSharp2021,
        None,
        Some(500),
    );

    let writer = std::fs::File::create("out.jpg").unwrap();
    let mut encoder = JpegEncoder::new_with_quality(writer, 85);
    encoder.encode_image(&convert_to_image_rs(resized)).unwrap();
}

fn convert_from_image_rs(image: DynamicImage) -> ImageF64 {
    let rgb = image.into_rgb8();
    let (width, height) = rgb.dimensions();
    let data = rgb.into_raw();

    ImageF64::new(
        data.into_iter().map(|val| val as f64 / 255.0).collect(),
        3,
        width,
        height,
    )
}

fn convert_to_image_rs(image: ImageF64) -> RgbImage {
    let width = image.width();
    let height = image.height();
    let buffer: Vec<_> = image.into();
    let data = buffer
        .into_iter()
        .map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8)
        .collect();

    RgbImage::from_vec(width, height, data).unwrap()
}
