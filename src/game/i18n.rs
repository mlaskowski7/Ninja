use bevy::prelude::Resource;

#[derive(Resource, Clone, Copy, Default, PartialEq, Eq, Debug)]
pub enum Language {
    #[default]
    English,
    Polish,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Phrase {
    english: &'static str,
    polish: &'static str,
}

pub const fn phrase(english: &'static str, polish: &'static str) -> Phrase {
    Phrase { english, polish }
}

pub const fn fixed(key: &'static str) -> Phrase {
    phrase(key, key)
}

impl Language {
    pub fn text(self, words: Phrase) -> &'static str {
        match self {
            Self::English => words.english,
            Self::Polish => words.polish,
        }
    }

    pub fn other(self) -> Self {
        match self {
            Self::English => Self::Polish,
            Self::Polish => Self::English,
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Self::English => "en",
            Self::Polish => "pl",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        match code {
            "en" => Some(Self::English),
            "pl" => Some(Self::Polish),
            _ => None,
        }
    }

    pub fn clock(self, hundredths: u32) -> String {
        let separator = self.text(phrase(".", ","));
        format!(
            "{}:{:02}{separator}{:02}",
            hundredths / 6000,
            hundredths / 100 % 60,
            hundredths % 100
        )
    }

    pub fn best_time(self, hundredths: u32) -> String {
        format!(
            "{} {}",
            self.text(phrase("Best", "Rekord")),
            self.clock(hundredths)
        )
    }

    pub fn points(self, score: u32) -> String {
        let noun = match self {
            Self::English if score == 1 => "point",
            Self::English => "points",
            Self::Polish if score == 1 => "punkt",
            Self::Polish if matches!(score % 10, 2..=4) && !matches!(score % 100, 12..=14) => {
                "punkty"
            }
            Self::Polish => "punktów",
        };
        format!("{score} {noun}")
    }

    pub fn best_score(self, score: u32) -> String {
        match self {
            Self::English => format!("Best {score} pts"),
            Self::Polish => format!("Rekord {score} pkt"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn points_agree_with_the_whole_number() {
        for (score, expected) in [
            (0, "0 punktów"),
            (1, "1 punkt"),
            (3, "3 punkty"),
            (12, "12 punktów"),
            (21, "21 punktów"),
            (24, "24 punkty"),
            (113, "113 punktów"),
            (122, "122 punkty"),
        ] {
            assert_eq!(Language::Polish.points(score), expected);
        }
        assert_eq!(Language::English.points(1), "1 point");
    }

    #[test]
    fn clocks_use_the_local_decimal_separator() {
        assert_eq!(Language::English.clock(6002), "1:00.02");
        assert_eq!(Language::Polish.clock(6002), "1:00,02");
    }
}
