use crate::World;
use std::{
    any::{Any, TypeId, type_name},
    collections::BTreeMap,
    fmt,
};

/// What rules tell each other within one tick. Not part of the world: a copy starts without any.
#[derive(Default)]
pub(crate) struct Mail(BTreeMap<TypeId, Box<dyn Kind>>);

/// All mail of one kind.
struct Pile<M> {
    all: Vec<M>,
    /// Someone has listened in this tick.
    heard: bool,
}

trait Kind: Any + Send + Sync {
    /// Empties it. Returns its name if some came after everyone had listened.
    fn forget(&mut self) -> Option<&'static str>;
}

impl<M: Send + Sync + 'static> Kind for Pile<M> {
    fn forget(&mut self) -> Option<&'static str> {
        let lost = !self.all.is_empty();
        let heard = std::mem::take(&mut self.heard);
        self.all.clear();
        #[cfg(not(fault = "late_mail_is_lost_in_silence"))]
        let late = heard && lost;
        #[cfg(fault = "late_mail_is_lost_in_silence")]
        let late = heard && lost && self.all.len() > 1;
        late.then(type_name::<M>)
    }
}

impl Clone for Mail {
    fn clone(&self) -> Self {
        Self::default()
    }
}

impl fmt::Debug for Mail {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} kinds of mail", self.0.len())
    }
}

impl World {
    fn pile<M: Send + Sync + 'static>(&mut self) -> &mut Pile<M> {
        let empty = || Box::new(Pile::<M> { all: Vec::new(), heard: false });
        let pile: &mut dyn Any = &mut **self.mail.0.entry(TypeId::of::<M>()).or_insert_with(|| empty());
        pile.downcast_mut().expect("stored under its own type")
    }

    /// Leaves a message for a rule that runs later in the same tick, such as "this shot hit". Whatever nobody
    /// hears is gone at the end of the tick, so nothing can depend on it later.
    pub fn tell<M: Send + Sync + 'static>(&mut self, message: M) {
        self.pile().all.push(message);
    }

    /// Takes every message of one kind, oldest first.
    pub fn hear<M: Send + Sync + 'static>(&mut self) -> Vec<M> {
        let pile = self.pile();
        pile.heard = true;
        std::mem::take(&mut pile.all)
    }

    /// For the engine, at the end of a tick. Returns what went wrong: mail that came after the rule that listens
    /// for it had run. Mail that no rule listens for is fine.
    pub fn forget_mail(&mut self) -> Vec<String> {
        let late = self.mail.0.values_mut().filter_map(|pile| pile.forget());
        late.map(|name| {
            let name = name.rsplit("::").next().unwrap_or(name);
            format!(
                "a {name} was told after the last rule that hears {name} had run, so it is lost. Run the rule that hears it later in the tick, or the one that tells it earlier"
            )
        })
        .collect()
    }
}
