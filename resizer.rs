use image::{self, imageops::FilterType};
use std::path::Path;

fn main() {
    let input_path = "input.jpg";
    let output_path = "output_resized.jpg";
    let new_width: u32 = 800;

    let img = image::open(&Path::new(input_path)).expect("Файл не найден");
    let scaled = img.resize(new_width, img.height() * new_width / img.width(), FilterType::Lanczos3);
    scaled.save(&Path::new(output_path)).expect("Ошибка сохранения");
    println!("Изображение успешно изменено: {}", output_path);
}
