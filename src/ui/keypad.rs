//! Buttons for the symbols a keyboard doesn't have.

use super::widgets::*;
use eframe::egui::text::{CCursor, CCursorRange};
use eframe::egui::text_edit::TextEditState;
use eframe::egui::{self, Id, Ui};

/// What the button says, what goes in before the cursor and after it, and a
/// description. Selected text ends up between the two.
type KeyCap = (&'static str, &'static str, &'static str, &'static str);

pub const NUMBER: &[KeyCap] = &[
    ("√", "√(", ")", "Square root"),
    ("π", "π", "", "Pi"),
    ("a/b", "(", ")/()", "Fraction"),
    ("x²", "²", "", "Squared"),
    ("xⁿ", "^(", ")", "Power"),
    ("×10ⁿ", "×10^", "", "Standard form"),
    ("eˣ", "e^(", ")", "Power of e"),
    ("ln", "ln(", ")", "Natural log"),
    ("( )", "(", ")", "Brackets"),
];
pub const ALGEBRA: &[KeyCap] = &[
    ("√", "√(", ")", "Square root"),
    ("π", "π", "", "Pi"),
    ("a/b", "(", ")/()", "Fraction"),
    ("x²", "²", "", "Squared"),
    ("x³", "³", "", "Cubed"),
    ("xⁿ", "^(", ")", "Power"),
    ("eˣ", "e^(", ")", "Power of e"),
    ("ln", "ln(", ")", "Natural log"),
    ("sin", "sin(", ")", "Sine"),
    ("cos", "cos(", ")", "Cosine"),
    ("tan", "tan(", ")", "Tangent"),
    ("sinh", "sinh(", ")", "Hyperbolic sine"),
    ("cosh", "cosh(", ")", "Hyperbolic cosine"),
    ("|x|", "|", "|", "Modulus"),
    ("( )", "(", ")", "Brackets"),
];
macro_rules! plain {
    ($($s:literal $n:literal),* $(,)?) => { &[$(($s, $s, "", $n)),*] };
}
pub const WRITING: &[KeyCap] = plain![
    "√" "Square root", "π" "Pi", "²" "Squared", "³" "Cubed", "ⁿ" "To the power n", "⁻¹" "To the power minus one", "½" "Half",
    "×" "Times", "÷" "Divide", "±" "Plus or minus", "≤" "At most", "≥" "At least", "≠" "Not equal", "≡" "Identical to", "≈" "Roughly",
    "→" "Tends to", "⇒" "Implies", "∈" "In the set", "∞" "Infinity", "∫" "Integral", "Σ" "Sum", "Δ" "Change in",
    "θ" "Theta", "λ" "Lambda", "μ" "Mu", "ω" "Omega", "ρ" "Rho", "Ω" "Ohms", "°" "Degrees",
    "∧" "And", "∨" "Or", "¬" "Not",
];

/// Puts a key's text into the box `id`, at its cursor or around its selection.
pub fn press(ctx: &egui::Context, id: Id, text: &mut String, key: &KeyCap) {
    let mut st = TextEditState::load(ctx, id).unwrap_or_default();
    let n = text.chars().count();
    let (a, b) = st.cursor.char_range().map_or((n, n), |r| {
        let (x, y) = (usize::from(r.primary.index).min(n), usize::from(r.secondary.index).min(n));
        (x.min(y), x.max(y))
    });
    let (new, at) = splice(text, a, b, key);
    *text = new;
    st.cursor.set_char_range(Some(CCursorRange::one(CCursor::new(at))));
    st.store(ctx, id);
    ctx.memory_mut(|m| m.request_focus(id));
}

/// The new text, and where the cursor goes.
fn splice(text: &str, a: usize, b: usize, key: &KeyCap) -> (String, usize) {
    let c: Vec<char> = text.chars().collect();
    let part = |r: &[char]| r.iter().collect::<String>();
    let (before, mid, after) = (part(&c[..a]), part(&c[a..b]), part(&c[b..]));
    let new = format!("{before}{}{mid}{}{after}", key.1, key.2);
    let start = a + key.1.chars().count();
    let at = if a == b {
        start
    } else if key.2.ends_with("()") {
        // the selection became the top of a fraction; go to the bottom
        start + (b - a) + key.2.chars().count() - 1
    } else {
        start + (b - a) + key.2.chars().count()
    };
    (new, at)
}

/// Draws the keys. True if one was pressed.
pub fn show(ui: &mut Ui, keys: &[KeyCap], id: Id, text: &mut String) -> bool {
    let mut hit = false;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(5.0, 5.0);
        for k in keys {
            if small(ui, k.0).on_hover_text(k.3).clicked() {
                press(ui.ctx(), id, text, k);
                hit = true;
            }
        }
    });
    hit
}

/// Turns typed "sqrt" and "pi" into the symbols, keeping the cursor in place.
pub fn symbols(ctx: &egui::Context, id: Id, text: &mut String) {
    for (word, sym) in [("sqrt", "√"), ("pi", "π")] {
        while let Some(i) = text.find(word) {
            let from = text[..i].chars().count();
            text.replace_range(i..i + word.len(), sym);
            if let Some(mut st) = TextEditState::load(ctx, id)
                && let Some(r) = st.cursor.char_range()
            {
                let at = usize::from(r.primary.index);
                let at = if at > from { at.saturating_sub(word.len() - 1).max(from + 1) } else { at };
                st.cursor.set_char_range(Some(CCursorRange::one(CCursor::new(at))));
                st.store(ctx, id);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn keys_land_at_the_cursor() {
        let k = |n: &str| ALGEBRA.iter().find(|k| k.0 == n).unwrap();
        assert_eq!(splice("5", 1, 1, k("√")), ("5√()".into(), 3));
        assert_eq!(splice("x+1", 0, 3, k("a/b")), ("(x+1)/()".into(), 7));
        assert_eq!(splice("ab", 1, 1, k("π")), ("aπb".into(), 2));
        assert_eq!(splice("2x", 0, 2, k("eˣ")), ("e^(2x)".into(), 6));
    }
    #[test]
    fn every_key_can_be_marked() {
        for k in ALGEBRA.iter().chain(NUMBER) {
            let (mut t, at) = splice("5", 1, 1, k);
            if !k.2.is_empty() {
                t = splice(&t, at, at, &("", "3", "", "")).0.replace("()", "(7)");
            } else if k.1.ends_with('^') {
                t.push('4');
            }
            assert!(crate::expr::parse(&t).is_ok(), "{} gives {t}", k.0);
        }
    }
}
