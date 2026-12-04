//! Rule operators.

/// A rule operator, spelled exactly as in Navidrome's JSON.
///
/// Operators this crate does not know are kept in [`Op::Unknown`] with their
/// original spelling, so rules from a newer server survive a round trip.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Op {
    /// `is`: equals.
    Is,
    /// `isNot`: does not equal.
    IsNot,
    /// `gt`: greater than.
    Gt,
    /// `lt`: less than.
    Lt,
    /// `contains`: substring match.
    Contains,
    /// `notContains`: no substring match.
    NotContains,
    /// `startsWith`: prefix match.
    StartsWith,
    /// `endsWith`: suffix match.
    EndsWith,
    /// `inTheRange`: value is `[low, high]`, both ends included.
    InTheRange,
    /// `before`: date is earlier than the given date.
    Before,
    /// `after`: date is later than the given date.
    After,
    /// `inTheLast`: date is within the last N days.
    InTheLast,
    /// `notInTheLast`: date is older than N days, or unset.
    NotInTheLast,
    /// `inPlaylist`: song is in the playlist with the given id.
    InPlaylist,
    /// `notInPlaylist`: song is not in the playlist with the given id.
    NotInPlaylist,
    /// `isMissing`: the field has no value.
    IsMissing,
    /// `isPresent`: the field has a value.
    IsPresent,
    /// An operator this crate does not know, with its raw name.
    Unknown(String),
}

impl Op {
    /// The 17 operators Navidrome defines.
    pub const KNOWN: [Op; 17] = [
        Op::Is,
        Op::IsNot,
        Op::Gt,
        Op::Lt,
        Op::Contains,
        Op::NotContains,
        Op::StartsWith,
        Op::EndsWith,
        Op::InTheRange,
        Op::Before,
        Op::After,
        Op::InTheLast,
        Op::NotInTheLast,
        Op::InPlaylist,
        Op::NotInPlaylist,
        Op::IsMissing,
        Op::IsPresent,
    ];

    /// The JSON key for this operator.
    pub fn as_str(&self) -> &str {
        match self {
            Op::Is => "is",
            Op::IsNot => "isNot",
            Op::Gt => "gt",
            Op::Lt => "lt",
            Op::Contains => "contains",
            Op::NotContains => "notContains",
            Op::StartsWith => "startsWith",
            Op::EndsWith => "endsWith",
            Op::InTheRange => "inTheRange",
            Op::Before => "before",
            Op::After => "after",
            Op::InTheLast => "inTheLast",
            Op::NotInTheLast => "notInTheLast",
            Op::InPlaylist => "inPlaylist",
            Op::NotInPlaylist => "notInPlaylist",
            Op::IsMissing => "isMissing",
            Op::IsPresent => "isPresent",
            Op::Unknown(name) => name,
        }
    }

    /// Parses a JSON key. Anything that is not an exact match becomes
    /// [`Op::Unknown`] so it is written back unchanged.
    pub fn from_name(name: &str) -> Op {
        Op::KNOWN
            .iter()
            .find(|op| op.as_str() == name)
            .cloned()
            .unwrap_or_else(|| Op::Unknown(name.to_owned()))
    }

    /// Whether this is one of the 17 known operators.
    pub fn is_known(&self) -> bool {
        !matches!(self, Op::Unknown(_))
    }
}

impl std::fmt::Display for Op {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}
