//! What players cost to run.

/// Bytes around each message on its way: WebSocket, encryption, TCP and IP. An estimate, measured by nobody yet.
const WRAPPING: u64 = 70;
const GIGABYTE: f64 = 1e9;
const HOUR: f64 = 3600.0;

/// What a world has used since it started, while somebody was in it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Usage {
    /// Seconds with at least one player.
    pub seconds: f64,
    /// The seconds of all players together.
    pub player_seconds: f64,
    /// Bytes for them, with what is wrapped around each message.
    pub bytes: u64,
    /// Seconds the steps took.
    pub busy: f64,
}

/// What a host charges, in dollars.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Prices {
    /// For each gigabyte that goes out.
    pub data: f64,
    /// For each hour of the machine.
    pub machine: f64,
}

/// Dollars for one player for one hour.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cost {
    pub data: f64,
    pub machine: f64,
}

impl Usage {
    /// Adds one tick. `messages` went out in it, with `bytes` in all.
    pub(crate) fn tick(&mut self, seconds: f64, players: usize, (messages, bytes): (u64, u64), busy: f64) {
        if players == 0 {
            return;
        }
        self.seconds += seconds;
        self.player_seconds += seconds * players as f64;
        self.bytes += bytes + messages * WRAPPING;
        self.busy += busy;
    }

    /// `None` if nobody has played.
    pub fn cost(&self, prices: Prices) -> Option<Cost> {
        let hours = self.player_seconds / HOUR;
        (hours > 0.0).then(|| Cost {
            data: self.bytes as f64 / GIGABYTE * prices.data / hours,
            machine: self.seconds / HOUR * prices.machine / hours,
        })
    }

    /// For people. `words` are the prices, such as `data=0.09 machine=0.20`.
    pub(crate) fn told(&self, words: &[String]) -> Result<String, String> {
        let prices = read(words)?;
        let Some(cost) = self.cost(prices) else {
            return Err("nobody has played here yet, so there is nothing to work out. Try again after some players have been in".to_owned());
        };
        let players = self.player_seconds / self.seconds;
        Ok(format!(
            "{:.2} cents for each player and hour: {:.2} for data at ${} per GB, {:.2} for the machine at ${} an hour
from {:.2} hours with {players:.1} players on average, who got {:.0} kbit/s each
steps took {:.0} % of the time. The machine's share assumes that it runs only this world
only what goes out to players is counted, not loading the page, and {WRAPPING} bytes around each message are an estimate",
            (cost.data + cost.machine) * 100.0,
            cost.data * 100.0,
            prices.data,
            cost.machine * 100.0,
            prices.machine,
            self.seconds / HOUR,
            self.bytes as f64 * 8.0 / 1000.0 / self.player_seconds,
            self.busy / self.seconds * 100.0,
        ))
    }
}

fn read(words: &[String]) -> Result<Prices, String> {
    let how = "Say what your host charges in dollars, for a GB that goes out and for an hour of the machine: cost data=0.09 machine=0.20";
    let mut prices = (None, None);
    for word in words {
        let (name, price) =
            word.split_once('=').ok_or_else(|| format!("\"{word}\" is not a price. {how}"))?;
        let price = price
            .parse::<f64>()
            .ok()
            .filter(|price| (0.0..=1e6).contains(price))
            .ok_or_else(|| format!("\"{price}\" is not a price in dollars. {how}"))?;
        match name {
            "data" => prices.0 = Some(price),
            "machine" => prices.1 = Some(price),
            _ => return Err(format!("there is no price for \"{name}\". {how}")),
        }
    }
    let (Some(data), Some(machine)) = prices else { return Err(format!("a price is missing. {how}")) };
    Ok(Prices { data, machine })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bill_adds_up() {
        let mut usage = Usage::default();
        let prices = Prices { data: 0.10, machine: 0.50 };
        assert_eq!(usage.cost(prices), None);
        usage.tick(3600.0, 0, (0, 0), 1.0);
        assert_eq!(usage, Usage::default(), "an empty world is not the players' bill");
        // An hour with 100 players, who get 20 GB together, and then one with 50 who get 10.
        usage.tick(3600.0, 100, (100, 20_000_000_000 - 100 * WRAPPING), 360.0);
        usage.tick(3600.0, 50, (0, 10_000_000_000), 360.0);
        let cost = usage.cost(prices).unwrap();
        assert!((cost.data - 0.02).abs() < 1e-12, "30 GB for 3 dollars, over 150 hours: {cost:?}");
        assert!((cost.machine - 1.0 / 150.0).abs() < 1e-12, "{cost:?}");
        let told = usage.told(&["data=0.1".to_owned(), "machine=0.5".to_owned()]).unwrap();
        assert!(told.starts_with("2.67 cents") && told.contains("75.0 players"), "{told}");
        for bad in
            [&["data=0.1"][..], &["data=x", "machine=1"], &["data=-1", "machine=1"], &["tea=1"], &["1"]]
        {
            let words: Vec<String> = bad.iter().map(ToString::to_string).collect();
            assert!(usage.told(&words).unwrap_err().contains("cost data=0.09"), "{bad:?}");
        }
    }
}
