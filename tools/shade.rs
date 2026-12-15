// Offline hemispherical visibility for vertex-painted meshes. Input is a
// triangle list of xyz f32s. Output is a visibility factor per corner.
use std::io::{self, Read, Write};
const N: usize = 384;
type V = [f32; 3];
fn sub(a: V, b: V) -> V {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn dot(a: V, b: V) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn main() {
    let mut input = Vec::new();
    io::stdin().read_to_end(&mut input).unwrap();
    let points: Vec<V> = input
        .chunks_exact(12)
        .map(|s| {
            std::array::from_fn(|i| f32::from_le_bytes(s[4 * i..4 * i + 4].try_into().unwrap()))
        })
        .collect();
    let mut lo = [f32::MAX; 3];
    let mut hi = [f32::MIN; 3];
    for p in &points {
        for i in 0..3 {
            lo[i] = lo[i].min(p[i]);
            hi[i] = hi[i].max(p[i]);
        }
    }
    let mid = std::array::from_fn(|i| (lo[i] + hi[i]) * 0.5);
    let span = sub(hi, lo);
    let scale = (N - 4) as f32 / dot(span, span).sqrt();
    let mut light = vec![0.; points.len()];
    let mut depth = vec![f32::MIN; N * N];
    const SAMPLES: usize = 40;
    for step in 0..SAMPLES {
        let (s, c) = (step as f32 * 2.399963).sin_cos();
        let up = (step as f32 + 0.5) / SAMPLES as f32;
        let r = (1. - up * up).sqrt();
        let v: Vec<V> = points
            .iter()
            .map(|&p| {
                let q = sub(p, mid);
                [
                    dot(q, [c, 0., -s]) * scale + N as f32 * 0.5,
                    dot(q, [-up * s, r, -up * c]) * scale + N as f32 * 0.5,
                    dot(q, [s * r, up, c * r]) * scale,
                ]
            })
            .collect();
        depth.fill(f32::MIN);
        for tri in v.chunks_exact(3) {
            let a = tri[0];
            let b = sub(tri[1], a);
            let c = sub(tri[2], a);
            let det = b[0] * c[1] - b[1] * c[0];
            if det.abs() < 0.001 {
                continue;
            }
            let range = |axis: usize| {
                let x = a[axis];
                let y = tri[1][axis];
                let z = tri[2][axis];
                x.min(y).min(z).ceil() as usize..=x.max(y).max(z).floor() as usize
            };
            for y in range(1) {
                for x in range(0) {
                    let dx = x as f32 - a[0];
                    let dy = y as f32 - a[1];
                    let u = (dx * c[1] - dy * c[0]) / det;
                    let w = (dy * b[0] - dx * b[1]) / det;
                    if u >= 0. && w >= 0. && u + w <= 1. {
                        let dst = &mut depth[y * N + x];
                        *dst = dst.max(a[2] + b[2] * u + c[2] * w);
                    }
                }
            }
        }
        for (i, p) in v.iter().enumerate() {
            let z = depth[p[1].round() as usize * N + p[0].round() as usize];
            if z - p[2] < 1.6 {
                light[i] += 1.;
            }
        }
    }
    let mut out = io::BufWriter::new(io::stdout());
    for l in light {
        out.write_all(&(0.49 + 0.51 * l / SAMPLES as f32).to_le_bytes())
            .unwrap();
    }
}
