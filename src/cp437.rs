//! Code page 437, the IBM PC's character set: what the games write is a
//! byte, what the terminal shows is its Unicode look-alike.

/// The glyphs for 0 to 31 as the PC's text mode draws them.
const LOW: [char; 32] = [
    ' ', '☺', '☻', '♥', '♦', '♣', '♠', '•', '◘', '○', '◙', '♂', '♀', '♪', '♫', '☼', '►', '◄', '↕',
    '‼', '¶', '§', '▬', '↨', '↑', '↓', '→', '←', '∟', '↔', '▲', '▼',
];

const HIGH: &str = "ÇüéâäàåçêëèïîìÄÅÉæÆôöòûùÿÖÜ¢£¥₧ƒáíóúñÑªº¿⌐¬½¼¡«»░▒▓│┤╡╢╖╕╣║╗╝╜╛┐└┴┬├─┼╞╟╚╔╩╦╠═╬╧╨╤╥╙╘╒╓╫╪┘┌█▄▌▐▀αßΓπΣσµτΦΘΩδ∞φε∩≡±≥≤⌠⌡÷≈°∙·√ⁿ²■ ";

/// The glyph a byte shows on screen.
pub fn glyph(b: u8) -> char {
    match b {
        0..=31 => LOW[b as usize],
        127 => '⌂',
        32..=126 => b as char,
        _ => HIGH.chars().nth((b - 128) as usize).unwrap_or(' '),
    }
}

/// The byte for a character in the Rust source of the ports, which are
/// written in Unicode: ASCII as it is, the rest by the table above.
pub fn byte(c: char) -> u8 {
    if (c as u32) < 128 {
        return c as u8;
    }
    if let Some(i) = HIGH.chars().position(|h| h == c) {
        return 128 + i as u8;
    }
    if let Some(i) = LOW.iter().position(|&h| h == c) {
        return i as u8;
    }
    if c == '⌂' {
        return 127;
    }
    b'?'
}

/// A Rust string as the bytes the game writes.
pub fn bytes(s: &str) -> Vec<u8> {
    s.chars().map(byte).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip() {
        for b in 32..=255u8 {
            if b == 255 {
                continue; // non-breaking space reads back as a space
            }
            assert_eq!(byte(glyph(b)), b, "byte {b}");
        }
        assert_eq!(byte('█'), 219);
        assert_eq!(byte('ⁿ'), 252);
        assert_eq!(byte('■'), 254);
        assert_eq!(glyph(2), '☻');
    }
}
