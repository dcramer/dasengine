use crate::{Key, websocket::sha1};

/// Who somebody is, at every visit. Their browser made up a secret key at the first one and shows it each time. The
/// account is worked out from the key and never the other way, so a stolen world lets nobody in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Account(pub u64);

impl Account {
    /// Someone without a key, or who is already here in another window. Nothing is kept for them.
    pub const GUEST: Self = Self(0);

    pub fn of(key: &Key) -> Self {
        if *key == [0; 16] {
            return Self::GUEST;
        }
        let mut long = b"das account ".to_vec();
        long.extend(key);
        let sum = sha1(&long);
        Self(u64::from_le_bytes(*sum.first_chunk().expect("it has 20 bytes")).max(1))
    }

    pub fn is_guest(self) -> bool {
        self == Self::GUEST
    }
}

#[test]
fn an_account_is_always_the_same_for_a_key_and_guests_have_none() {
    let key = |i: u8| [i; 16];
    assert_eq!(Account::of(&key(3)), Account::of(&key(3)));
    assert_ne!(Account::of(&key(3)), Account::of(&key(4)));
    assert!(Account::of(&key(0)).is_guest() && !Account::of(&key(1)).is_guest());
}
