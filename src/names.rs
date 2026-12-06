//! The series is called Gemwhip here. The Pascal level files are read as
//! they are, and a few of their floor plans spell the old name in letters
//! on the floor ("the#lost#adventures#of#kroz"). `levels` swaps those
//! rows as the source is loaded: the name grows by three letters, so each
//! swap takes three cells of wall (`#`) or, where there is none, of the
//! words or floor beside it, and every row keeps its length.

/// (as in the source, as played), CP437 bytes, each pair the same length.
const LEVEL_TEXT: &[(&[u8], &[u8])] = &[
    // lost2
    (b"\\//#the#lost#adventures#of#kroz#", b"\\//##lost#adventures#of#gemwhip#"),
    // lost2
    (b"#####of#kroz", b"##of#gemwhip"),
    // lost2
    (b"###lair#of#kroz###", b"##lair#of#gemwhip#"),
    // lost2
    (b"#your#last#exploration#of#kroz\xb7#in#the#final#crusade\xb4##with#a###", b"#your#last#exploration#of#gemwhip\xb7#in#the#final#crusade\xb4#with#a#"),
    // lost2
    (b"#dangerous#kingdom#of#kroz\xb4##only#one#way#to#find#out\xb4\xb4\xb4########", b"#dangerous#kingdom#of#gemwhip\xb4##only#one#way#to#find#out\xb4\xb4\xb4#####"),
    // lost2
    (b"#give#up\xc3##you#have#discovered#new#items#in#kroz\xb4##some#areas###", b"#give#up\xc3#you#have#discovered#new#items#in#gemwhip\xb4#some#areas##"),
    // lost2
    (b"#trouble#spots\xb4##kroz#will#beat#you\xb7#you#cannot#accept#defeat\xc3##", b"#trouble#spots\xb4#gemwhip#will#beat#you\xb7#you#cannot#accept#defeat\xc3"),
    // lost2
    (b"#what#other#mysteries#await#in#kroz\xb5############", b"#what#other#mysteries#await#in#gemwhip\xb5#########"),
    // lost2
    (b"##tunnels#of#kroz###########", b"##tunnels#of#gemwhip########"),
    // lost2
    (b"#force#that#pervades#the#entire#kroz#kingdom\xb4##as#you#drink####", b"#force#that#pervades#the#entire#gemwhip#kingdom\xb4##as#you#drink#"),
    // lost2
    (b"#wonder#who#built#this#strange#place#called#kroz\xb7#and#why\xb5##if##", b"#wonder#who#built#this#strange#place#called#gemwhip\xb7#and#why\xb5#if"),
    // lost2
    (b"#story#on#kroz\xb4##a#welcome#burst#of#excitement#urges#you#on\xb4\xb4\xb4##", b"#story#on#gemwhip\xb4#a#welcome#burst#of#excitement#urges#you#on\xb4\xb4\xb4"),
    // lost2b
    (b"#you\xb6ve#traveled#deeper#into#kroz#", b"#you\xb6ve#gone#deeper#into#gemwhip##"),
    // lost2b
    (b"#the#sacred#chamber#of#kroz#", b"##sacred#chamber#of#gemwhip#"),
    // return
    (b"D##return#to#kroz##", b"D#return#to#gemwhip"),
    // return
    (b"###thank#you#for#playing#kroz####K", b"#thank#you#for#playing#gemwhip###K"),
    // temple
    (b"               #temple#of#kroz#", b"              temple#of#gemwhip"),
    // crusade
    (b"crusade#of#kroz#       ", b"crusade#of#gemwhip     "),
];

/// The level source with the name swapped in its floor plans.
pub fn levels(src: &[u8]) -> Vec<u8> {
    let mut out = src.to_vec();
    for (old, new) in LEVEL_TEXT {
        if let Some(i) = out.windows(old.len()).position(|w| w == *old) {
            out[i..i + new.len()].copy_from_slice(new);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const SOURCES: [&[u8]; 5] = [
        include_bytes!("../source/LOSTKROZ/MASTER/LOST2.LEV"),
        include_bytes!("../source/LOSTKROZ/MASTER/LOST2B.LEV"),
        include_bytes!("../source/SUPERKZ/RETURN/RETURN.LEV"),
        include_bytes!("../source/SUPERKZ/TEMPLE/TEMPLE.LEV"),
        include_bytes!("../source/SUPERKZ/FINAL/CRUSADE.LEV"),
    ];

    /// Every swap keeps its row's length and finds its row exactly once.
    #[test]
    fn every_swap_fits_once() {
        for (old, new) in LEVEL_TEXT {
            assert_eq!(old.len(), new.len(), "{}", String::from_utf8_lossy(old));
            let found: usize = SOURCES.iter().map(|s| s.windows(old.len()).filter(|w| w == old).count()).sum();
            assert_eq!(found, 1, "{}", String::from_utf8_lossy(old));
        }
    }

    /// No floor plan spells the old name once the swaps are made, and the
    /// rest of the source is untouched.
    #[test]
    fn no_floor_plan_keeps_the_old_name() {
        let all = [
            include_bytes!("../source/LOSTKROZ/MASTER/LOST1.LEV").as_slice(),
            SOURCES[0],
            SOURCES[1],
            SOURCES[2],
            SOURCES[3],
            SOURCES[4],
        ];
        for src in all {
            let swapped = levels(src);
            assert_eq!(swapped.len(), src.len());
            for row in swapped.split(|&b| b == b'\n') {
                let row = String::from_utf8_lossy(row).to_ascii_lowercase();
                if row.trim_start().starts_with("fp[") {
                    assert!(!row.contains("kroz"), "{row}");
                }
            }
        }
    }
}
