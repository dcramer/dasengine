/// What a word needs after it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Takes {
    /// A number, or the name of a number that the kind has with `set`.
    Number,
    /// Somebody to look for: a group of the game such as `person`, or a kind.
    Group,
    /// One of the kind's needs.
    Need,
    /// One of the game's [`Words::bonuses`].
    Bonus,
    /// How a bonus counts: `add`, `share`, `times`, `most` or `least`.
    How,
    /// Any word. Only the game knows what it means.
    Name,
}

/// Something that can be asked or done.
#[derive(Clone, Copy, Debug)]
pub struct Word {
    pub name: &'static str,
    pub takes: &'static [Takes],
    /// For people, and for errors.
    pub says: &'static str,
}

/// The words that a game adds to those of the engine. Start from [`Words::NONE`].
#[derive(Clone, Copy, Debug)]
pub struct Words {
    /// Whom creatures can look for. Every kind can be looked for by its own name as well.
    pub groups: &'static [&'static str],
    /// Conditions. [`Around::answer`](crate::Around) answers them.
    pub asks: &'static [Word],
    /// Effects. They come back as [`Order`](crate::Order)s.
    pub does: &'static [Word],
    /// What can happen to something, besides `used` and `hit`. See [`happen`](crate::happen).
    pub events: &'static [&'static str],
    /// What the browser can show, and the number for [`Shown`](crate::Shown).
    pub shows: &'static [(&'static str, u32)],
    /// What [`das_bonuses`] can change, and the game's number for it.
    pub bonuses: &'static [(&'static str, u16)],
}

impl Words {
    pub const NONE: Self = Self { groups: &[], asks: &[], does: &[], events: &[], shows: &[], bonuses: &[] };
}

use Takes::{Bonus, Group, How, Need, Number};

const fn word(name: &'static str, takes: &'static [Takes], says: &'static str) -> Word {
    Word { name, takes, says }
}

/// Conditions that every game has.
pub const ASKS: &[Word] = &[
    word(
        "near",
        &[Group, Number],
        "somebody of these is within so many metres. Whoever keeps low gets nearer",
    ),
    word("sees", &[Group, Number], "the same, and nothing solid is between them"),
    word("saw", &[Group, Number], "was near or saw one of these in the last so many seconds"),
    word("hurt", &[Number], "was hurt or warned in the last so many seconds"),
    word("wants", &[Need, Number], "a need is over this, from 0 to 1"),
    word("weak", &[Number], "has less than this share of its health"),
    word("away", &[Number], "is further than so many metres from its home"),
    word("hours", &[Number, Number], "it is between these hours, also over midnight"),
    word("sometimes", &[Number, Number], "in this share of all times, each so many seconds long"),
];

/// What a row can do. It goes on for as long as the row has its turn.
pub const GOES: &[Word] = &[
    word("rest", &[], "stands"),
    word("look", &[], "turns to whom it is about"),
    word(
        "wander",
        &[Number, Number],
        "walks about, so many metres around its home, at so many metres a second",
    ),
    word("home", &[Number], "goes home, at so many metres a second"),
    word(
        "go-to",
        &[Number, Number],
        "goes to whom it is about until so many metres away, at so many metres a second",
    ),
    word(
        "circle",
        &[Number, Number],
        "goes around whom it is about, so many metres away, at so many metres a second",
    ),
    word("flee", &[Number], "goes away from whom it is about, at so many metres a second"),
];

/// What happens once.
pub const DOES: &[Word] = &[
    word("hurt", &[Number], "takes so much health from whom it is about. Less than 0 mends"),
    word("push", &[Number, Number], "throws whom it is about up and away, in metres a second"),
    word(
        "bonus",
        &[Bonus, How, Number, Number],
        "changes a value of whom it is about by so much, for so many seconds",
    ),
    word(
        "alarm",
        &[Number],
        "warns its kind within so many metres of whom it is about, as if that had hurt them",
    ),
    word("change", &[Need, Number], "raises one of its own needs by so much, or lowers it"),
    word("forget", &[], "forgets everybody"),
    word("vanish", &[], "is gone"),
];

/// Those that need somebody.
pub(crate) const ABOUT_SOMEBODY: &[&str] = &["look", "go-to", "circle", "flee", "push", "bonus", "alarm"];
