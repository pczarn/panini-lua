pub use cfg::SymbolSource;
pub use miniserde::json;
pub use gearley::utils;
pub use compact_bocage::Bocage;
pub use gearley::{DefaultGrammar, Recognizer, RecognizerParseExt};
pub use gearley::utils::ParseError;
pub use cfg_load::advanced::LexerMap;
pub use cfg::Symbol;

#[macro_export]
macro_rules! classify {
    ({"ascii": [$([$($ascii:expr),*]),+], "ranges": {
        $($range_ch:tt : [$($range_sym:expr),*]),*
    }}) => {
        Classify::new(&[$(&[$($ascii),*]),+], |ch: char| -> &'static [u32] {
            fn found(last: &'static [u32], ch: char, s: &str) -> bool {
                ch < s.chars().next().expect("no char")
            }
            let last: &'static [u32] = &[];
            $(
                if found(last, ch, $range_ch) {
                    return last;
                }
                let last: &'static [u32] = &[$($range_sym),*];
            )*
            &[]
        })
    };
}

pub struct Classify<F> {
    ascii: &'static [&'static [u32]],
    f: F
}

impl<F> Classify<F>
    where F: Fn(char) -> &'static [u32]
{
    pub fn new(ascii: &'static [&'static [u32]], f: F) -> Self {
        Self { ascii, f }
    }

    pub fn get(&self, ch: char) -> impl Iterator<Item = Symbol> {
        let list = if ch.is_ascii() {
            self.ascii[ch as usize]
        } else {
            (self.f)(ch)
        };
        list.iter().copied().map(|it| {
            SymbolSource::generate_fresh().nth(it as usize).unwrap()
        })
    }
}
