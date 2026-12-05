//! Icône du programme : une bulle de discussion bleue et une flèche de téléchargement blanche,
//! dessinées à la taille voulue plutôt que lues d'un fichier. Sert aux fenêtres et, à la
//! compilation pour Windows (`build.rs`), au fichier de l'exécutable.

/// Formes, de la plus basse à la plus haute, sur une grille de 64 × 64.
const SHAPES: [(Shape, [u8; 3]); 5] = [
    // Bulle et sa pointe, en bas à gauche.
    (Shape::RoundRect(4.0, 6.0, 60.0, 46.0, 9.0), BUBBLE),
    (Shape::Triangle([(12.0, 40.0), (28.0, 40.0), (10.0, 58.0)]), BUBBLE),
    // Flèche vers le bas, posée sur un trait.
    (Shape::RoundRect(27.0, 12.0, 37.0, 28.0, 0.0), ARROW),
    (Shape::Triangle([(18.0, 26.0), (46.0, 26.0), (32.0, 38.0)]), ARROW),
    (Shape::RoundRect(18.0, 39.0, 46.0, 42.0, 0.0), ARROW),
];
const GRID: f32 = 64.0;
const BUBBLE: [u8; 3] = [0x2f, 0x80, 0xed];
const ARROW: [u8; 3] = [0xff, 0xff, 0xff];

enum Shape {
    /// Gauche, haut, droite, bas, rayon des coins.
    RoundRect(f32, f32, f32, f32, f32),
    /// Sommets.
    Triangle([(f32, f32); 3]),
}

impl Shape {
    fn contains(&self, x: f32, y: f32) -> bool {
        match *self {
            Shape::RoundRect(left, top, right, bottom, radius) => {
                // Distance au rectangle intérieur, réduit du rayon : nulle dedans.
                let dx = x - x.clamp(left + radius, right - radius);
                let dy = y - y.clamp(top + radius, bottom - radius);
                (left..right).contains(&x) && (top..bottom).contains(&y) && dx * dx + dy * dy <= radius * radius
            }
            Shape::Triangle([a, b, c]) => {
                // Du même côté des trois arêtes, quel que soit le sens des sommets.
                let side = |(x1, y1): (f32, f32), (x2, y2): (f32, f32)| (x2 - x1) * (y - y1) - (y2 - y1) * (x - x1);
                let sides = [side(a, b), side(b, c), side(c, a)];
                sides.iter().all(|s| *s >= 0.0) || sides.iter().all(|s| *s <= 0.0)
            }
        }
    }
}

/// Points mesurés par pixel et par côté : bords lissés aux petites tailles.
const SAMPLES: usize = 4;

/// Image carrée de `size` pixels, en RGBA (alpha non prémultiplié).
pub fn rgba(size: usize) -> Vec<u8> {
    let mut image = Vec::with_capacity(size * size * 4);
    for row in 0..size {
        for col in 0..size {
            // Somme des couleurs des points couverts, et leur nombre.
            let (mut sum, mut covered) = ([0u32; 3], 0u32);
            for sy in 0..SAMPLES {
                for sx in 0..SAMPLES {
                    let at = |pixel: usize, sample: usize| {
                        (pixel as f32 + (sample as f32 + 0.5) / SAMPLES as f32) * GRID / size as f32
                    };
                    let (x, y) = (at(col, sx), at(row, sy));
                    if let Some((_, color)) = SHAPES.iter().rev().find(|(shape, _)| shape.contains(x, y)) {
                        for (s, c) in sum.iter_mut().zip(color) {
                            *s += u32::from(*c);
                        }
                        covered += 1;
                    }
                }
            }
            let average = |s: u32| s.checked_div(covered).unwrap_or(0) as u8;
            let alpha = covered * 255 / (SAMPLES * SAMPLES) as u32;
            image.extend([average(sum[0]), average(sum[1]), average(sum[2]), alpha as u8]);
        }
    }
    image
}

#[cfg(test)]
mod tests {
    #[test]
    fn rgba() {
        let image = super::rgba(64);
        let pixel = |x: usize, y: usize| &image[(y * 64 + x) * 4..][..4];
        assert_eq!(image.len(), 64 * 64 * 4);
        // Hors de la bulle, coin arrondi, bulle, pointe, flèche (tige, pointe, trait).
        assert_eq!(pixel(0, 0), [0, 0, 0, 0]);
        assert_eq!(pixel(4, 6), [0, 0, 0, 0]);
        assert_eq!(pixel(10, 20), [0x2f, 0x80, 0xed, 0xff]);
        assert_eq!(pixel(14, 50), [0x2f, 0x80, 0xed, 0xff]);
        for (x, y) in [(31, 15), (32, 34), (20, 40)] {
            assert_eq!(pixel(x, y), [0xff, 0xff, 0xff, 0xff]);
        }
        assert_eq!(super::rgba(16).len(), 16 * 16 * 4);
    }
}
