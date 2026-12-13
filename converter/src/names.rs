//! File names on the card: `NN_name`, where `NN` is the song's place in the list (so filename
//! order is play order) and `name` is a plain-ASCII version of the song's name.

/// Longest `name` part, so names stay readable in a file manager.
const MAX_NAME: usize = 24;

/// The base name (no extension) for the song at `position` (from 0) of `count`.
pub fn base_name(position: usize, count: usize, name: &str) -> String {
    let digits = count.max(1).to_string().len().max(2);
    let mut clean = String::new();
    let mut gap = false;
    for c in name.chars() {
        let c = fold(c);
        if c.is_ascii_alphanumeric() {
            if gap && !clean.is_empty() {
                clean.push('_');
            }
            gap = false;
            clean.push(c.to_ascii_lowercase());
            if clean.len() >= MAX_NAME {
                break;
            }
        } else {
            gap = true;
        }
    }
    if clean.is_empty() {
        clean.push_str("song");
    }
    format!("{:0digits$}_{}", position + 1, clean)
}

/// A few common accented letters to their plain ones; anything else that isn't ASCII becomes a
/// gap.
fn fold(c: char) -> char {
    match c {
        'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' | 'À' | 'Á' | 'Â' | 'Ã' | 'Ä' | 'Å' => 'a',
        'ç' | 'Ç' => 'c',
        'è' | 'é' | 'ê' | 'ë' | 'È' | 'É' | 'Ê' | 'Ë' => 'e',
        'ì' | 'í' | 'î' | 'ï' | 'Ì' | 'Í' | 'Î' | 'Ï' => 'i',
        'ñ' | 'Ñ' => 'n',
        'ò' | 'ó' | 'ô' | 'õ' | 'ö' | 'ø' | 'Ò' | 'Ó' | 'Ô' | 'Õ' | 'Ö' | 'Ø' => 'o',
        'ù' | 'ú' | 'û' | 'ü' | 'Ù' | 'Ú' | 'Û' | 'Ü' => 'u',
        'ý' | 'ÿ' | 'Ý' => 'y',
        'ß' => 's',
        c => c,
    }
}

/// A file's name without its extension and folders, for showing and for pairing songs with
/// pictures.
pub fn stem(file_name: &str) -> &str {
    let name = file_name.rsplit(['/', '\\']).next().unwrap_or(file_name);
    match name.rsplit_once('.') {
        Some((stem, _)) if !stem.is_empty() => stem,
        _ => name,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names() {
        assert_eq!(base_name(0, 5, "Wheels on the Bus"), "01_wheels_on_the_bus");
        assert_eq!(base_name(11, 120, "Duck!"), "012_duck");
        assert_eq!(
            base_name(1, 2, "  Fête   à   l'école "),
            "02_fete_a_l_ecole"
        );
        assert_eq!(base_name(2, 3, "???"), "03_song");
        assert_eq!(
            base_name(0, 1, "a very long name that goes on and on and on"),
            "01_a_very_long_name_that_go"
        );
    }

    #[test]
    fn stems() {
        assert_eq!(stem("music/Wheels.mp3"), "Wheels");
        assert_eq!(stem("a.b.gif"), "a.b");
        assert_eq!(stem(".hidden"), ".hidden");
        assert_eq!(stem("noext"), "noext");
    }
}
