//! One mesh for the clay surface, inset line and alternating straw segments.
//! Shrinking moves the cached vertices without rebuilding indices or sampling trig.
use super::{CENTER, START_RADIUS};
use macroquad::prelude::*;

// 80 sectors × 9 bands × 6 indices fits a single default Macroquad batch.
const SIDES: usize = 80;
pub(super) struct Ring {
    mesh: Mesh,
    radius: f32,
}

impl Default for Ring {
    fn default() -> Self {
        let layers = [
            (0.0, 0xe5be87),
            (0.715, 0xdbad73),
            (0.720, 0xc89a65),
            (0.726, 0xdbad73),
            (0.98, 0xd7a970),
            (1.0, 0xca965c),
            (1.005, 0xffe6bc),
            (1.026, 0xe0b476),
            (1.042, 0xa57548),
            (1.047, 0x926440),
        ];
        let mut mesh = Mesh {
            vertices: Vec::with_capacity((SIDES + 1) * layers.len()),
            indices: Vec::with_capacity(SIDES * (layers.len() - 1) * 6),
            texture: None,
        };
        for step in 0..=SIDES {
            let angle = (step % SIDES) as f32 * std::f32::consts::TAU / SIDES as f32;
            for (layer, &(scale, hex)) in layers.iter().enumerate() {
                let mut tint = Color::from_hex(hex);
                let braid = layer >= 6 && step % 2 == 1;
                if braid {
                    tint.r *= 0.90;
                    tint.g *= 0.86;
                    tint.b *= 0.83;
                }
                let offset = angle + if layer == 7 { 0.021 } else { 0. };
                let x = offset.cos() * scale;
                let y = offset.sin() * scale;
                mesh.vertices.push(Vertex::new(0., 0., 0., x, y, tint));
                if step < SIDES && layer + 1 < layers.len() {
                    let a = (step * layers.len() + layer) as u16;
                    let b = a + layers.len() as u16;
                    mesh.indices
                        .extend_from_slice(&[a, a + 1, b + 1, a, b + 1, b]);
                }
            }
        }
        let mut ring = Self { mesh, radius: 0. };
        ring.resize(START_RADIUS);
        ring
    }
}
impl Ring {
    pub(super) fn resize(&mut self, radius: f32) {
        if self.radius == radius {
            return;
        }
        self.radius = radius;
        for v in &mut self.mesh.vertices {
            v.position = (CENTER + v.uv * radius).extend(0.);
        }
    }
    pub(super) fn draw(&self) {
        draw_mesh(&self.mesh);
    }
}
