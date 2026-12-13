//! Turns Arabic text into the characters egui can draw correctly.
//!
//! egui lays text out left to right and does not join Arabic letters. So
//! before drawing, each letter is swapped for the form it takes in its
//! position in a word (isolated, initial, medial or final), and the Arabic
//! runs are put in right-to-left visual order. Only display uses this; the
//! stored text is never changed.

#[derive(Clone, Copy, PartialEq)]
enum Join {
    /// Not a letter, or a letter that never joins (hamza).
    None,
    /// Joins to the letter before it only (alef, dal, waw, ...).
    Right,
    /// Joins on both sides.
    Dual,
}

/// The four presentation forms: isolated, final, initial, medial.
/// A zero means the letter has no such form.
type Forms = [u32; 4];

fn letter(c: char) -> Option<(Join, Forms)> {
    let r = |iso, fin| (Join::Right, [iso, fin, 0, 0]);
    let d = |iso, fin, ini, med| (Join::Dual, [iso, fin, ini, med]);
    let entry = match c {
        '\u{0621}' => (Join::None, [0xFE80, 0, 0, 0]), // ء
        '\u{0622}' => r(0xFE81, 0xFE82),               // آ
        '\u{0623}' => r(0xFE83, 0xFE84),               // أ
        '\u{0624}' => r(0xFE85, 0xFE86),               // ؤ
        '\u{0625}' => r(0xFE87, 0xFE88),               // إ
        '\u{0626}' => d(0xFE89, 0xFE8A, 0xFE8B, 0xFE8C), // ئ
        '\u{0627}' => r(0xFE8D, 0xFE8E),               // ا
        '\u{0628}' => d(0xFE8F, 0xFE90, 0xFE91, 0xFE92), // ب
        '\u{0629}' => r(0xFE93, 0xFE94),               // ة
        '\u{062A}' => d(0xFE95, 0xFE96, 0xFE97, 0xFE98), // ت
        '\u{062B}' => d(0xFE99, 0xFE9A, 0xFE9B, 0xFE9C), // ث
        '\u{062C}' => d(0xFE9D, 0xFE9E, 0xFE9F, 0xFEA0), // ج
        '\u{062D}' => d(0xFEA1, 0xFEA2, 0xFEA3, 0xFEA4), // ح
        '\u{062E}' => d(0xFEA5, 0xFEA6, 0xFEA7, 0xFEA8), // خ
        '\u{062F}' => r(0xFEA9, 0xFEAA),               // د
        '\u{0630}' => r(0xFEAB, 0xFEAC),               // ذ
        '\u{0631}' => r(0xFEAD, 0xFEAE),               // ر
        '\u{0632}' => r(0xFEAF, 0xFEB0),               // ز
        '\u{0633}' => d(0xFEB1, 0xFEB2, 0xFEB3, 0xFEB4), // س
        '\u{0634}' => d(0xFEB5, 0xFEB6, 0xFEB7, 0xFEB8), // ش
        '\u{0635}' => d(0xFEB9, 0xFEBA, 0xFEBB, 0xFEBC), // ص
        '\u{0636}' => d(0xFEBD, 0xFEBE, 0xFEBF, 0xFEC0), // ض
        '\u{0637}' => d(0xFEC1, 0xFEC2, 0xFEC3, 0xFEC4), // ط
        '\u{0638}' => d(0xFEC5, 0xFEC6, 0xFEC7, 0xFEC8), // ظ
        '\u{0639}' => d(0xFEC9, 0xFECA, 0xFECB, 0xFECC), // ع
        '\u{063A}' => d(0xFECD, 0xFECE, 0xFECF, 0xFED0), // غ
        '\u{0641}' => d(0xFED1, 0xFED2, 0xFED3, 0xFED4), // ف
        '\u{0642}' => d(0xFED5, 0xFED6, 0xFED7, 0xFED8), // ق
        '\u{0643}' => d(0xFED9, 0xFEDA, 0xFEDB, 0xFEDC), // ك
        '\u{0644}' => d(0xFEDD, 0xFEDE, 0xFEDF, 0xFEE0), // ل
        '\u{0645}' => d(0xFEE1, 0xFEE2, 0xFEE3, 0xFEE4), // م
        '\u{0646}' => d(0xFEE5, 0xFEE6, 0xFEE7, 0xFEE8), // ن
        '\u{0647}' => d(0xFEE9, 0xFEEA, 0xFEEB, 0xFEEC), // ه
        '\u{0648}' => r(0xFEED, 0xFEEE),               // و
        '\u{0649}' => r(0xFEEF, 0xFEF0),               // ى
        '\u{064A}' => d(0xFEF1, 0xFEF2, 0xFEF3, 0xFEF4), // ي
        _ => return None,
    };
    Some(entry)
}

/// Lam followed by an alef: one ligature. Returns (isolated, final) forms.
fn lam_alef(alef: char) -> Option<[u32; 2]> {
    match alef {
        '\u{0622}' => Some([0xFEF5, 0xFEF6]),
        '\u{0623}' => Some([0xFEF7, 0xFEF8]),
        '\u{0625}' => Some([0xFEF9, 0xFEFA]),
        '\u{0627}' => Some([0xFEFB, 0xFEFC]),
        _ => None,
    }
}

/// Harakat and other combining marks, which stay on the letter before them.
fn is_mark(c: char) -> bool {
    matches!(c, '\u{064B}'..='\u{065F}' | '\u{0670}')
}

pub fn is_arabic(c: char) -> bool {
    matches!(c,
        '\u{0600}'..='\u{06FF}'
        | '\u{0750}'..='\u{077F}'
        | '\u{08A0}'..='\u{08FF}'
        | '\u{FB50}'..='\u{FDFF}'
        | '\u{FE70}'..='\u{FEFF}')
}

/// One letter (or ligature) with the marks that follow it.
struct Unit {
    join: Join,
    /// Isolated, final, initial, medial. Index 0 is used when nothing else fits.
    forms: Forms,
    /// Output for the letter itself, before the joining form is chosen.
    fallback: char,
    marks: String,
}

fn units_of(run: &[char]) -> Vec<Unit> {
    let mut units: Vec<Unit> = Vec::new();
    let mut i = 0;
    while i < run.len() {
        let c = run[i];
        if is_mark(c) {
            match units.last_mut() {
                Some(last) => last.marks.push(c),
                None => units.push(Unit {
                    join: Join::None,
                    forms: [0; 4],
                    fallback: c,
                    marks: String::new(),
                }),
            }
            i += 1;
            continue;
        }
        // Lam + alef becomes a single ligature.
        if c == '\u{0644}' {
            if let Some(&next) = run.get(i + 1) {
                if let Some([iso, fin]) = lam_alef(next) {
                    units.push(Unit {
                        join: Join::Right,
                        forms: [iso, fin, 0, 0],
                        fallback: char::from_u32(iso).unwrap_or(c),
                        marks: String::new(),
                    });
                    i += 2;
                    continue;
                }
            }
        }
        match letter(c) {
            Some((join, forms)) => units.push(Unit {
                join,
                forms,
                fallback: c,
                marks: String::new(),
            }),
            None => units.push(Unit {
                join: Join::None,
                forms: [0; 4],
                fallback: c,
                marks: String::new(),
            }),
        }
        i += 1;
    }
    units
}

/// Shape one run of Arabic characters, returning them in visual (left to right) order.
fn shape_run(run: &[char]) -> String {
    let units = units_of(run);
    let n = units.len();
    let mut out: Vec<String> = Vec::with_capacity(n);
    for i in 0..n {
        let unit = &units[i];
        let prev_joins = i > 0 && units[i - 1].join == Join::Dual && unit.join != Join::None;
        let next_joins =
            unit.join == Join::Dual && i + 1 < n && units[i + 1].join != Join::None;
        let idx = match (prev_joins, next_joins) {
            (false, false) => 0,
            (true, false) => 1,
            (false, true) => 2,
            (true, true) => 3,
        };
        let form = unit.forms[idx];
        let ch = if form != 0 {
            char::from_u32(form).unwrap_or(unit.fallback)
        } else {
            // A form is missing for this position, so fall back to the nearest one.
            let alt = unit.forms.iter().copied().find(|&f| f != 0).unwrap_or(0);
            char::from_u32(alt).unwrap_or(unit.fallback)
        };
        let mut cluster = String::new();
        cluster.push(ch);
        cluster.push_str(&unit.marks);
        out.push(cluster);
    }
    // Visual order: the last letter of the word is drawn first (leftmost).
    out.reverse();
    out.concat()
}

/// Text ready to draw with egui: Arabic is shaped and each Arabic run is
/// reversed, and on lines that contain Arabic the runs are put right to left.
/// Non-Arabic text (English, numbers) keeps its own order.
pub fn display(text: &str) -> String {
    text.lines()
        .map(display_line)
        .collect::<Vec<_>>()
        .join("\n")
}

fn display_line(line: &str) -> String {
    // Split into runs of Arabic and of everything else. Spaces stay with the
    // run they are in, so words in a mixed line keep their spacing.
    let mut runs: Vec<(bool, Vec<char>)> = Vec::new();
    for c in line.chars() {
        let arabic = is_arabic(c) || is_mark(c);
        let neutral = c.is_whitespace();
        match runs.last_mut() {
            Some((kind, chars)) if *kind == arabic || neutral => chars.push(c),
            _ => runs.push((arabic, vec![c])),
        }
    }
    let has_arabic = runs.iter().any(|(arabic, _)| *arabic);
    let rendered: Vec<String> = runs
        .iter()
        .map(|(arabic, chars)| {
            if *arabic {
                shape_run(chars)
            } else {
                chars.iter().collect()
            }
        })
        .collect();
    if has_arabic {
        rendered.into_iter().rev().collect()
    } else {
        rendered.concat()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letters_take_joined_forms_in_a_word() {
        // ب joins to the following ا: initial form, then final form, shown in reverse.
        assert_eq!(shape_run(&['ب', 'ا']), "\u{FE8E}\u{FE91}");
        // A lone letter is isolated.
        assert_eq!(shape_run(&['ب']), "\u{FE8F}");
    }

    #[test]
    fn lam_alef_becomes_a_ligature() {
        assert_eq!(shape_run(&['ل', 'ا']), "\u{FEFB}");
    }

    #[test]
    fn marks_stay_on_their_letter() {
        // بَ (ba with fatha) alone: isolated form followed by the fatha.
        assert_eq!(shape_run(&['ب', '\u{064E}']), "\u{FE8F}\u{064E}");
    }

    #[test]
    fn mixed_line_keeps_latin_in_order_and_puts_arabic_first() {
        let out = display("Allah الله");
        assert!(out.ends_with("Allah "), "got {out:?}");
        assert!(out.chars().next().map(|c| c >= '\u{FB50}').unwrap_or(false));
    }

    #[test]
    fn latin_only_text_is_untouched() {
        assert_eq!(display("Subhanallah"), "Subhanallah");
    }
}
