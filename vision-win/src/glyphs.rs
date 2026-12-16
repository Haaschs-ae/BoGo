//! Chiffres reconnus à leur forme. La reconnaissance de texte de Windows saute souvent un
//! chiffre seul (le « 1 » d'un villageois sur une ressource), mais lit bien les nombres de
//! plusieurs chiffres du panneau (stocks : « 150 », « 1566 »). Le jeu écrit tous ces chiffres
//! avec la même police : on apprend la forme de chaque chiffre dans les nombres bien lus, puis on
//! reconnaît par comparaison ceux que la lecture a sautés.

use crate::common::{blobs_in, Cell, Word};

/// Grille d'une forme : la tache mise à la hauteur de la grille, largeur à l'échelle, centrée.
pub const GLYPH_W: usize = 12;
pub const GLYPH_H: usize = 16;
pub type Glyph = [bool; GLYPH_W * GLYPH_H];

/// Formes retenues par chiffre, au plus (les plus récentes).
const PER_DIGIT: usize = 12;
/// Écart maximal accepté avec la forme la plus proche, en cases de la grille (sur 192).
const MAX_DISTANCE: usize = 24;
/// Écart minimal entre le meilleur chiffre et le suivant : sinon, dans le doute, rien.
const MIN_MARGIN: usize = 8;

/// Forme d'une tache de l'image (texte sombre sur fond clair, 4 octets par pixel).
pub fn glyph(image: &[u8], width: usize, cell: &Cell) -> Glyph {
    let mut out = [false; GLYPH_W * GLYPH_H];
    let scale = GLYPH_H as f64 / cell.h.max(1) as f64;
    let gw = ((cell.w as f64 * scale).round() as usize).clamp(1, GLYPH_W);
    let offset = (GLYPH_W - gw) / 2;
    for gy in 0..GLYPH_H {
        let sy = cell.y + (((gy as f64 + 0.5) / scale) as usize).min(cell.h - 1);
        for gx in 0..gw {
            let sx = cell.x + (((gx as f64 + 0.5) / scale) as usize).min(cell.w - 1);
            out[gy * GLYPH_W + offset + gx] = image[(sy * width + sx) * 4] < 128;
        }
    }
    out
}

fn distance(a: &Glyph, b: &Glyph) -> usize {
    a.iter().zip(b.iter()).filter(|(x, y)| x != y).count()
}

/// Taches d'un mot ou d'une case, de gauche à droite : les morceaux trop petits (virgule,
/// poussière) écartés, à moins de la moitié de la plus haute.
pub fn segment(image: &[u8], width: usize, rect: &Cell) -> Vec<Cell> {
    let pad = 2;
    let x0 = rect.x.saturating_sub(pad);
    let y0 = rect.y.saturating_sub(pad);
    let mut blobs = blobs_in(image, width, (x0, rect.x + rect.w + pad), (y0, rect.y + rect.h + pad));
    let tallest = blobs.iter().map(|b| b.h).max().unwrap_or(0);
    blobs.retain(|b| b.h * 2 >= tallest && b.h >= 4);
    blobs.sort_by_key(|b| b.x);
    blobs
}

#[derive(Default)]
pub struct Glyphs {
    known: Vec<(char, Glyph)>,
}

impl Glyphs {
    /// Retient la forme de chaque chiffre d'un nombre bien lu, si le découpage en taches donne
    /// autant de taches que de chiffres (sinon, on ne sait pas quelle tache est quel chiffre).
    pub fn learn(&mut self, image: &[u8], width: usize, word: &Word) {
        let text: String = word.text.chars().map(|c| if c == 'O' || c == 'o' { '0' } else { c }).collect();
        if text.is_empty() || text.len() > 6 || !text.chars().all(|c| c.is_ascii_digit()) {
            return;
        }
        let rect = Cell { x: word.x.max(0.0) as usize, y: word.y.max(0.0) as usize, w: word.w.max(1.0) as usize, h: word.h.max(1.0) as usize };
        let blobs = segment(image, width, &rect);
        if blobs.len() != text.len() {
            return;
        }
        for (digit, blob) in text.chars().zip(blobs.iter()) {
            self.add(digit, glyph(image, width, blob));
        }
    }

    pub fn add(&mut self, digit: char, shape: Glyph) {
        // Une forme presque identique à une déjà retenue n'apprend rien.
        if self.known.iter().any(|(d, g)| *d == digit && distance(g, &shape) <= 2) {
            return;
        }
        self.known.push((digit, shape));
        let same: Vec<usize> = self.known.iter().enumerate().filter(|(_, (d, _))| *d == digit).map(|(i, _)| i).collect();
        if same.len() > PER_DIGIT {
            self.known.remove(same[0]);
        }
    }

    /// Le chiffre de cette forme, s'il ressemble nettement à un seul chiffre appris.
    pub fn classify(&self, shape: &Glyph) -> Option<char> {
        let mut best: Vec<(char, usize)> = Vec::new();
        for (digit, known) in &self.known {
            let d = distance(known, shape);
            match best.iter_mut().find(|(c, _)| c == digit) {
                Some(entry) => entry.1 = entry.1.min(d),
                None => best.push((*digit, d)),
            }
        }
        best.sort_by_key(|(_, d)| *d);
        let (digit, d) = *best.first()?;
        let margin = best.get(1).map(|(_, d2)| d2 - d).unwrap_or(usize::MAX);
        (d <= MAX_DISTANCE && margin >= MIN_MARGIN).then_some(digit)
    }

    /// Le nombre écrit dans une case (un ou plusieurs chiffres), si chacun est reconnu.
    pub fn read(&self, image: &[u8], width: usize, cell: &Cell) -> Option<String> {
        let blobs = segment(image, width, cell);
        if blobs.is_empty() || blobs.len() > 3 {
            return None;
        }
        blobs.iter().map(|b| self.classify(&glyph(image, width, b))).collect()
    }

    #[cfg(test)]
    pub fn len(&self) -> usize {
        self.known.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const W: usize = 200;
    const H: usize = 60;

    /// Dessine des chiffres simplifiés (traits noirs sur fond blanc) : 1, 0, 7, 4.
    fn draw(img: &mut [u8], digit: char, x: usize, y: usize) {
        let mut fill = |x0: usize, y0: usize, w: usize, h: usize| {
            for yy in y0..y0 + h {
                for xx in x0..x0 + w {
                    let i = (yy * W + xx) * 4;
                    img[i..i + 3].copy_from_slice(&[0, 0, 0]);
                }
            }
        };
        match digit {
            '1' => fill(x + 4, y, 3, 20),
            '0' => {
                fill(x, y, 12, 3);
                fill(x, y + 17, 12, 3);
                fill(x, y, 3, 20);
                fill(x + 9, y, 3, 20);
            }
            '7' => {
                fill(x, y, 12, 3);
                fill(x + 9, y, 3, 20);
            }
            '4' => {
                fill(x, y, 3, 11);
                fill(x, y + 9, 12, 3);
                fill(x + 9, y, 3, 20);
            }
            _ => unreachable!(),
        }
    }

    fn image(digits: &[(char, usize)]) -> Vec<u8> {
        let mut img = vec![255u8; W * H * 4];
        for &(d, x) in digits {
            draw(&mut img, d, x, 20);
        }
        img
    }

    #[test]
    fn apprend_dans_un_nombre_bien_lu_puis_reconnait_un_chiffre_seul() {
        // « 1074 » lu par la reconnaissance de texte : quatre taches, quatre chiffres appris.
        let learned = image(&[('1', 10), ('0', 30), ('7', 50), ('4', 70)]);
        let mut glyphs = Glyphs::default();
        glyphs.learn(&learned, W, &Word { text: "1074".into(), x: 10.0, y: 20.0, w: 72.0, h: 20.0 });
        assert_eq!(glyphs.len(), 4);
        // Un « 1 » seul, ailleurs, que la lecture a sauté : reconnu à sa forme.
        let alone = image(&[('1', 120)]);
        assert_eq!(glyphs.read(&alone, W, &Cell { x: 120, y: 20, w: 12, h: 20 }), Some("1".to_string()));
        // « 41 » dans une case : deux chiffres reconnus.
        let two = image(&[('4', 100), ('1', 116)]);
        assert_eq!(glyphs.read(&two, W, &Cell { x: 100, y: 20, w: 28, h: 20 }), Some("41".to_string()));
    }

    #[test]
    fn n_apprend_rien_d_un_mot_mal_decoupe_ni_ne_devine_sans_modele() {
        let img = image(&[('1', 10), ('0', 30)]);
        let mut glyphs = Glyphs::default();
        // Trois chiffres lus pour deux taches : on ne sait pas lesquels, rien n'est appris.
        glyphs.learn(&img, W, &Word { text: "100".into(), x: 10.0, y: 20.0, w: 32.0, h: 20.0 });
        assert_eq!(glyphs.len(), 0);
        assert_eq!(glyphs.read(&img, W, &Cell { x: 10, y: 20, w: 12, h: 20 }), None);
        // Un mot qui n'est pas un nombre n'apprend rien non plus.
        glyphs.learn(&img, W, &Word { text: "lo".into(), x: 10.0, y: 20.0, w: 32.0, h: 20.0 });
        assert_eq!(glyphs.len(), 0);
    }
}
