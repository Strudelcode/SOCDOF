//! Off-screen renderer for the real screens.
//!
//! The preview binary and the session proof both have to turn one egui frame into a PNG without a
//! display. This module keeps that rasteriser in the library: it runs a screen function in a
//! headless [`Context`], keeps the font atlas up to date and rasterises the tessellated triangles
//! into RGBA pixels. The images show exactly the shapes the desktop window draws.

use std::collections::HashMap;
use std::fs;
use std::path::Path;

use egui::epaint::Primitive;
use egui::{Context, ImageData, Pos2, RawInput, Rect, TextureId, Vec2};

#[derive(Clone)]
struct Texture {
    size: [usize; 2],
    pixels: Vec<[u8; 4]>,
}

impl Texture {
    fn from_image(image: &ImageData) -> Self {
        match image {
            ImageData::Color(image) => Self {
                size: image.size,
                pixels: image.pixels.iter().map(|pixel| pixel.to_array()).collect(),
            },
            ImageData::Font(image) => Self {
                size: image.size,
                pixels: image
                    .srgba_pixels(None)
                    .map(|pixel| pixel.to_array())
                    .collect(),
            },
        }
    }

    fn patch(&mut self, pos: [usize; 2], image: &ImageData) {
        let patch = Self::from_image(image);
        for y in 0..patch.size[1] {
            for x in 0..patch.size[0] {
                let target_x = pos[0] + x;
                let target_y = pos[1] + y;
                if target_x < self.size[0] && target_y < self.size[1] {
                    self.pixels[target_y * self.size[0] + target_x] =
                        patch.pixels[y * patch.size[0] + x];
                }
            }
        }
    }

    fn sample(&self, u: f32, v: f32) -> [u8; 4] {
        if self.size[0] == 0 || self.size[1] == 0 {
            return [255, 255, 255, 255];
        }
        let x = (u * self.size[0] as f32 - 0.5).clamp(0.0, self.size[0] as f32 - 1.0);
        let y = (v * self.size[1] as f32 - 0.5).clamp(0.0, self.size[1] as f32 - 1.0);
        let x0 = x.floor() as usize;
        let y0 = y.floor() as usize;
        let x1 = (x0 + 1).min(self.size[0] - 1);
        let y1 = (y0 + 1).min(self.size[1] - 1);
        let fx = x - x0 as f32;
        let fy = y - y0 as f32;
        let p00 = self.pixels[y0 * self.size[0] + x0];
        let p10 = self.pixels[y0 * self.size[0] + x1];
        let p01 = self.pixels[y1 * self.size[0] + x0];
        let p11 = self.pixels[y1 * self.size[0] + x1];
        let mut out = [0u8; 4];
        for channel in 0..4 {
            let top = p00[channel] as f32 * (1.0 - fx) + p10[channel] as f32 * fx;
            let bottom = p01[channel] as f32 * (1.0 - fx) + p11[channel] as f32 * fx;
            out[channel] = (top * (1.0 - fy) + bottom * fy).round().clamp(0.0, 255.0) as u8;
        }
        out
    }
}

/// One RGBA image of a rasterised frame.
pub struct Frame {
    /// Image width in pixels.
    pub width: usize,
    /// Image height in pixels.
    pub height: usize,
    /// RGBA pixels, row by row.
    pub pixels: Vec<u8>,
}

impl Frame {
    /// Returns the RGBA colour of one pixel.
    pub fn pixel(&self, x: usize, y: usize) -> [u8; 4] {
        let index = (y * self.width + x) * 4;
        [
            self.pixels[index],
            self.pixels[index + 1],
            self.pixels[index + 2],
            self.pixels[index + 3],
        ]
    }

    /// Writes the image as a PNG file, creating the parent folder when needed.
    pub fn save(&self, path: impl AsRef<Path>) -> Result<(), Box<dyn std::error::Error>> {
        let path = path.as_ref();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let file = fs::File::create(path)?;
        let mut encoder = png::Encoder::new(file, self.width as u32, self.height as u32);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header()?;
        writer.write_image_data(&self.pixels)?;
        Ok(())
    }
}

/// Headless egui host that runs the real screen functions and rasterises their frames.
pub struct Offscreen {
    ctx: Context,
    textures: HashMap<TextureId, Texture>,
    width: usize,
    height: usize,
    time: f64,
    shapes: Vec<egui::epaint::ClippedShape>,
    pixels_per_point: f32,
}

impl Offscreen {
    /// Creates a host for a `width` × `height` pixel frame.
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            ctx: crate::theme::headless_context(),
            textures: HashMap::new(),
            width,
            height,
            time: 1.0,
            shapes: Vec::new(),
            pixels_per_point: 1.0,
        }
    }

    /// The egui context, so callers can read responses and input state.
    pub fn ctx(&self) -> &Context {
        &self.ctx
    }

    /// Frame size in pixels.
    pub fn size(&self) -> (usize, usize) {
        (self.width, self.height)
    }

    /// Runs one frame of `draw` with the given events and keeps the painted shapes for capture.
    pub fn run(
        &mut self,
        events: Vec<egui::Event>,
        draw: impl FnOnce(&Context),
    ) -> egui::FullOutput {
        self.time += 1.0 / 60.0;
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(
                Pos2::ZERO,
                Vec2::new(self.width as f32, self.height as f32),
            )),
            events,
            time: Some(self.time),
            ..Default::default()
        };
        let output = self.ctx.run(input, draw);
        for (id, image) in &output.textures_delta.set {
            if let Some(pos) = image.pos {
                if let Some(texture) = self.textures.get_mut(id) {
                    texture.patch(pos, &image.image);
                }
            } else {
                self.textures.insert(*id, Texture::from_image(&image.image));
            }
        }
        self.shapes = output.shapes.clone();
        self.pixels_per_point = output.pixels_per_point;
        output
    }

    /// All text runs of the last frame, in paint order.
    pub fn texts(&self) -> Vec<String> {
        let mut out = Vec::new();
        for shape in &self.shapes {
            collect_text(&shape.shape, &mut out);
        }
        out
    }

    /// The whole text of the last frame, joined with newlines.
    pub fn text(&self) -> String {
        self.texts().join("\n")
    }

    /// Rasterises the last frame over `background`.
    pub fn capture(&self, background: egui::Color32) -> Frame {
        let primitives = self
            .ctx
            .tessellate(self.shapes.clone(), self.pixels_per_point);
        let mut pixels = vec![0u8; self.width * self.height * 4];
        for pixel in pixels.chunks_exact_mut(4) {
            pixel.copy_from_slice(&[background.r(), background.g(), background.b(), 255]);
        }
        let scale = self.pixels_per_point;
        for primitive in primitives {
            let clip = primitive.clip_rect;
            let clip_min_x = (clip.min.x * scale).floor().max(0.0) as i32;
            let clip_min_y = (clip.min.y * scale).floor().max(0.0) as i32;
            let clip_max_x = (clip.max.x * scale).ceil().min(self.width as f32) as i32;
            let clip_max_y = (clip.max.y * scale).ceil().min(self.height as f32) as i32;
            if clip_max_x <= clip_min_x || clip_max_y <= clip_min_y {
                continue;
            }
            let Primitive::Mesh(mesh) = primitive.primitive else {
                continue;
            };
            let texture = self.textures.get(&mesh.texture_id);
            for triangle in mesh.indices.chunks_exact(3) {
                raster_triangle(
                    &mut pixels,
                    self.width,
                    (clip_min_x, clip_min_y, clip_max_x, clip_max_y),
                    [
                        mesh.vertices[triangle[0] as usize],
                        mesh.vertices[triangle[1] as usize],
                        mesh.vertices[triangle[2] as usize],
                    ],
                    texture,
                    scale,
                );
            }
        }
        Frame {
            width: self.width,
            height: self.height,
            pixels,
        }
    }
}

fn collect_text(shape: &egui::Shape, out: &mut Vec<String>) {
    match shape {
        egui::Shape::Text(text) => out.push(text.galley.text().to_string()),
        egui::Shape::Vec(shapes) => {
            for shape in shapes {
                collect_text(shape, out);
            }
        }
        _ => {}
    }
}

fn raster_triangle(
    pixels: &mut [u8],
    width: usize,
    clip: (i32, i32, i32, i32),
    vertices: [egui::epaint::Vertex; 3],
    texture: Option<&Texture>,
    pixels_per_point: f32,
) {
    let points = vertices.map(|vertex| {
        (
            vertex.pos.x * pixels_per_point,
            vertex.pos.y * pixels_per_point,
            vertex.uv,
            vertex.color.to_array(),
        )
    });
    let (ax, ay, _, _) = points[0];
    let (bx, by, _, _) = points[1];
    let (cx, cy, _, _) = points[2];
    let area = edge(ax, ay, bx, by, cx, cy);
    if area.abs() < 0.0001 {
        return;
    }
    let min_x = ax.min(bx).min(cx).floor().max(clip.0 as f32) as i32;
    let max_x = ax.max(bx).max(cx).ceil().min(clip.2 as f32) as i32;
    let min_y = ay.min(by).min(cy).floor().max(clip.1 as f32) as i32;
    let max_y = ay.max(by).max(cy).ceil().min(clip.3 as f32) as i32;
    if max_x <= min_x || max_y <= min_y {
        return;
    }

    for y in min_y..max_y {
        for x in min_x..max_x {
            let px = x as f32 + 0.5;
            let py = y as f32 + 0.5;
            let w0 = edge(bx, by, cx, cy, px, py) / area;
            let w1 = edge(cx, cy, ax, ay, px, py) / area;
            let w2 = edge(ax, ay, bx, by, px, py) / area;
            if w0 < -0.0001 || w1 < -0.0001 || w2 < -0.0001 {
                continue;
            }
            let u = points[0].2.x * w0 + points[1].2.x * w1 + points[2].2.x * w2;
            let v = points[0].2.y * w0 + points[1].2.y * w1 + points[2].2.y * w2;
            let mut color = [0u8; 4];
            for (channel, value) in color.iter_mut().enumerate() {
                *value = (points[0].3[channel] as f32 * w0
                    + points[1].3[channel] as f32 * w1
                    + points[2].3[channel] as f32 * w2)
                    .round()
                    .clamp(0.0, 255.0) as u8;
            }
            let sample = texture
                .map(|texture| texture.sample(u, v))
                .unwrap_or([255; 4]);
            let src = [
                ((color[0] as u16 * sample[0] as u16) / 255) as u8,
                ((color[1] as u16 * sample[1] as u16) / 255) as u8,
                ((color[2] as u16 * sample[2] as u16) / 255) as u8,
                ((color[3] as u16 * sample[3] as u16) / 255) as u8,
            ];
            if src[3] == 0 {
                continue;
            }
            let index = (y as usize * width + x as usize) * 4;
            let inverse = 255 - src[3] as u16;
            pixels[index] = (src[0] as u16 + pixels[index] as u16 * inverse / 255).min(255) as u8;
            pixels[index + 1] =
                (src[1] as u16 + pixels[index + 1] as u16 * inverse / 255).min(255) as u8;
            pixels[index + 2] =
                (src[2] as u16 + pixels[index + 2] as u16 * inverse / 255).min(255) as u8;
            pixels[index + 3] = 255;
        }
    }
}

fn edge(ax: f32, ay: f32, bx: f32, by: f32, px: f32, py: f32) -> f32 {
    (px - ax) * (by - ay) - (py - ay) * (bx - ax)
}
