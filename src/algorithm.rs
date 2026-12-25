//! ImageHash horizontal dHash. Each row of a 9×8 grayscale image contributes
//! eight bits, set only where the right pixel is brighter than the left.

use perceptual_core::pixels::{gray_lanczos, pack_hex};

pub fn hash(image: &crate::Rgb<'_>) -> Vec<String> {
    let gray = gray_lanczos(image, 9, 8);
    let bits = gray
        .chunks_exact(9)
        .flat_map(|row| row.windows(2).map(|pair| pair[1] > pair[0]));
    vec![pack_hex(bits)]
}

#[cfg(test)]
mod tests {
    use super::hash;

    #[test]
    fn packs_only_strict_rises_in_row_order() {
        let mut pixels = [0; 9 * 8 * 3];
        for (row, col) in [(1, 1), (2, 8), (3, 3), (7, 5)] {
            let start = (row * 9 + col) * 3;
            pixels[start..start + 3].fill(255);
        }
        let image = crate::Rgb {
            width: 9,
            height: 8,
            pixels: &pixels,
        };
        assert_eq!(hash(&image), ["0080012000000008"]);
    }
}
