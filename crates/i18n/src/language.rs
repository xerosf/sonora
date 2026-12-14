use unic_langid::{LanguageIdentifier, langid};

mod generated {
    include!(concat!(env!("OUT_DIR"), "/locales.rs"));
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub enum Language {
    English,
}

impl Language {
    pub const ALL: [Self; 1] = [Self::English];

    pub fn id(self) -> &'static str {
        match self {
            Self::English => "en-US",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::English => "English",
        }
    }

    /// The mark this language puts before the fraction of a decimal number written in Latin
    /// digits.
    pub fn decimal_separator(self) -> char {
        match self {
            Self::English => '.',
        }
    }

    pub(crate) fn tag(self) -> LanguageIdentifier {
        match self {
            Self::English => langid!("en-US"),
        }
    }

    pub(crate) fn sources(self) -> &'static [(&'static str, &'static str)] {
        generated::sources(self.id())
    }
}
