// Prevent console window in addition to Slint window in Windows release builds when, e.g., starting the app via file manager. Ignored on other platforms.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::error::Error;
use slint::{Image, Rgba8Pixel, SharedPixelBuffer};
// use std::path::Path;
use std::rc::Rc;
use std::cell::RefCell;

use noise::{NoiseFn, Perlin};
use rand::Rng;

slint::include_modules!();

// trait Scallable {
//     fn scale(&self) -> f64;
// }

// #[derive(Clone)]
// struct BoundedParam {
//     val: u32,
//     min: u32,
//     max: u32,
//     step: u32,
// }

// #[derive(Clone)]
// struct ScaledBoundedParam {
//     val: u32,
//     min: u32,
//     max: u32,
//     step: u32,
//     scale: f64,
// }

// impl Scallable for ScaledBoundedParam {
//     fn scale(&self) -> f64 { self.val as f64 / self.scale }
// }

// #[derive(Clone)]
// struct PaintApp {
//     image: Option<(u32, u32, Handle)>, // ancho, alto, pixels RGBA
//     octaves: BoundedParam,
//     lacunarity: ScaledBoundedParam,
//     persistence: ScaledBoundedParam,
//     frequency: ScaledBoundedParam,
//     amplitude: ScaledBoundedParam,
//     img_width: BoundedParam,
//     img_height: BoundedParam,
// }

#[derive(Clone)]
struct PaintApp {
    // image: Option<(u32, u32, Handle)>, // ancho, alto, pixels RGBA // TODO ¿Necesitamos arrastrar esto? ¿Cual es el tipo correcto?
    octaves: u32,
    lacunarity: u32,
    persistence: u32,
    frequency: u32,
    amplitude: u32,
    img_width: u32,
    img_height: u32,
}


fn fractal_noise(perlin: &Perlin, pos: [f64; 2], octaves: u32, lacunarity: f64, persistence: f64,
                    mut frequency: f64, mut amplitude: f64) -> f64 {
    let mut total = 0.0;
    // let mut frequency = 1.0;
    // let mut amplitude = 1.0;
    let mut maxvalue = 0.0;

    for _ in 0..octaves {
        total += perlin.get([pos[0] * frequency, pos[1] * frequency]) * amplitude;

        maxvalue += amplitude;
        amplitude *= persistence;
        frequency *= lacunarity;
    }

    ((total / maxvalue) + 1.0 ) / 2.0 // Normalizamos a -1.0..1.0 (más o menos)
}

fn renderPerlinNoise(_perlin: &Perlin, paintApp: &PaintApp) -> Image {
    
    // 1. Definir dimensiones
    let width = 200;
    let height = 200;
    // 2. Crear un buffer de píxeles compartido
    let mut pixel_buffer = SharedPixelBuffer::<Rgba8Pixel>::new(width, height);
    
    // 3. Obtener un slice mutable para "pintar" píxel a píxel
    let pixels = pixel_buffer.make_mut_bytes();

    // 3.5 Cosas de perlin
    let seed = rand::thread_rng().r#gen();
    let perlin = Perlin::new(seed);

    // 4. Pintar (Ejemplo: un degradado o patrón)
    // Cada píxel RGBA ocupa 4 bytes
    for y in 0..height {
        for x in 0..width {
            let pixel_index = (y * width + x) as usize * 4;
            let i = x as f64 / width as f64;
            let j = y as f64 / height as f64;
            // TODO estás con los sliders.
            let prev = 255.99999 * fractal_noise(&perlin, [i, j],
                paintApp.octaves,
                paintApp.lacunarity as f64 / 10.0,
                paintApp.persistence as f64 / 100.0,
                paintApp.frequency as f64 / 100.0,
                paintApp.amplitude as f64 / 100.0);

            pixels[pixel_index]     = prev as u8;         // Rojo
            pixels[pixel_index + 1] = prev as u8;         // Verde
            pixels[pixel_index + 2] = prev as u8;        // Azul
            pixels[pixel_index + 3] = 255;             // Alpha (Opaco)
            println!("Pixel at ({}, {}): R={}, G={}, B={}, A={}", x, y, pixels[pixel_index], pixels[pixel_index + 1], pixels[pixel_index + 2], pixels[pixel_index + 3]);
        }
    }

    // 5. Convertir el buffer en una imagen de Slint y devolverla
    Image::from_rgba8(pixel_buffer)
}

fn main() -> Result<(), Box<dyn Error>> {
    let ui = AppWindow::new()?;
    let paintApp = Rc::new(RefCell::new(PaintApp {
        octaves: 8,
        lacunarity: 34,
        persistence: 50,
        frequency: 50,
        amplitude: 50,
        img_width: 200,
        img_height: 200,
    })); // // 3.4, 0.5, 0.5, 0.5

    ui.on_request_increase_value({
        let ui_handle = ui.as_weak();
        move || {
            let ui = ui_handle.unwrap();
            ui.set_counter(ui.get_counter() + 1);
        }
    });

    ui.on_request_decrease_value({
        let ui_handle = ui.as_weak();
        move || {
            let ui = ui_handle.unwrap();
            ui.set_counter(ui.get_counter() - 1);
        }
    });

    ui.on_generar({
        let ui_handle = ui.as_weak();
        let paint_app = paintApp.clone();
        move || {
            let ui = ui_handle.unwrap();
            let image = renderPerlinNoise(&Perlin::new(rand::thread_rng().r#gen()), &paint_app.borrow());
            ui.set_lienzo(image);
        }
    });

    ui.on_changed_octaves({
        let paint_app = paintApp.clone();
        move |value| {
            println!("changed octaves: value = {}", value);
            paint_app.borrow_mut().octaves = value as u32;
        }
    });

    // ui.on_change_lacunarity(| value |{
    //     paintApp.lacunarity = value;
    // });

    // ui.on_change_persistence(| value |{
    //     paintApp.persistence = value;
    // });

    // ui.on_change_frequency(| value |{
    //     paintApp.frequency = value;
    // });

    // ui.on_change_amplitude(| value |{
    //     paintApp.amplitude = value;
    // });

    // ui.on_change_img_width(| value |{
    //     paintApp.img_width = value;
    // });

    // ui.on_change_img_height(| value |{
    //     paintApp.img_height = value;
    // });

    ui.run()?;

    Ok(())
}