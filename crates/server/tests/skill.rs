//! How well the engine finds out who is good.

use das_math::Random;
use das_server::{Skill, chance, fair_sides, learn};

/// People whose real skill nobody knows play 6 against 6. Who wins is partly luck.
#[test]
fn matches_show_who_is_good() {
    let mut random = Random::new(4);
    let mut bell = |wide: f32| (0..6).map(|_| random.between(-1.0, 1.0)).sum::<f32>() / 2.0_f32.sqrt() * wide;
    let truth: Vec<f32> = (0..120).map(|_| 25.0 + bell(8.0)).collect();
    let mut known = vec![Skill::default(); 120];
    let mut random = Random::new(5);
    let (mut expected, mut came, mut close) = ([0.0_f32; 5], [0.0_f32; 5], [0.0_f32; 5]);
    for round in 0..1200 {
        let mut all: Vec<usize> = (0..120).collect();
        let people: Vec<usize> =
            (0..12).map(|_| all.swap_remove(random.below(all.len() as u32) as usize)).collect();
        let skills: Vec<Skill> = people.iter().map(|who| known[*who]).collect();
        let of = fair_sides(&skills, 2);
        let mut sides =
            [0, 1].map(|side| (0..12).filter(|i| of[*i] == side).map(|i| people[i]).collect::<Vec<_>>());
        let strength = |side: &[usize]| side.iter().map(|who| truth[*who]).sum::<f32>();
        let likely = |side: &[usize]| side.iter().map(|who| known[*who]).collect::<Vec<_>>();
        let first = chance(&likely(&sides[0]), &likely(&sides[1]));
        // With 4.2 more skill a side wins three times out of four. That is what the engine takes luck to be.
        let real =
            1.0 / (1.0 + das_math::exp((strength(&sides[1]) - strength(&sides[0])) / (25.0 / 6.0 * 1.414)));
        let wins = random.between(0.0, 1.0) < real;
        if round > 300 {
            let bin = ((first * 5.0) as usize).min(4);
            (expected[bin], came[bin], close[bin]) =
                (expected[bin] + first, came[bin] + f32::from(u8::from(wins)), close[bin] + 1.0);
        }
        if !wins {
            sides.swap(0, 1);
        }
        let mut result: Vec<Vec<Skill>> = sides.iter().map(|side| likely(side)).collect();
        learn(&mut result, false);
        for (who, skill) in sides.iter().flatten().zip(result.iter().flatten()) {
            known[*who] = *skill;
        }
    }
    let mean = |of: &dyn Fn(usize) -> f32| (0..120).map(of).sum::<f32>() / 120.0;
    let (a, b) = (mean(&|i| truth[i]), mean(&|i| known[i].guess));
    let both = mean(&|i| (truth[i] - a) * (known[i].guess - b));
    let square = |x: f32| x * x;
    let alike = both / (mean(&|i| square(truth[i] - a)) * mean(&|i| square(known[i].guess - b))).sqrt();
    println!(
        "120 people after about 120 matches each: {alike:.3} alike, unsure by {:.2}",
        mean(&|i| known[i].unsure)
    );
    assert!(alike > 0.85, "{alike}");
    for bin in (0..5).filter(|bin| close[*bin] > 60.0) {
        let (expected, came) = (expected[bin] / close[bin], came[bin] / close[bin]);
        println!("said {expected:.2}, came {came:.2}, in {} matches", close[bin]);
        assert!((expected - came).abs() < 0.12, "said {expected}, and {came} came");
    }
}

#[test]
fn a_match_moves_everyone_the_right_way() {
    let new = Skill::default();
    let mut sides = vec![vec![new], vec![new], vec![new]];
    learn(&mut sides, false);
    let [first, second, third] = [0, 1, 2].map(|side| sides[side][0]);
    assert!(first.guess > 27.0 && (second.guess - 25.0).abs() < 0.01 && third.guess < 23.0, "{sides:?}");
    assert!(first.unsure < new.unsure);
    // A draw between equals says nothing about who is better.
    let mut sides = vec![vec![new; 2], vec![new; 2]];
    learn(&mut sides, true);
    assert!(
        sides.iter().flatten().all(|skill| (skill.guess - 25.0).abs() < 1e-3 && skill.unsure < new.unsure)
    );
    // Beating somebody much better says more than beating somebody much worse.
    let (good, bad) = (Skill { guess: 40.0, unsure: 3.0 }, Skill { guess: 10.0, unsure: 3.0 });
    let after = |winner: Skill, loser: Skill| {
        let mut sides = vec![vec![winner], vec![loser]];
        learn(&mut sides, false);
        sides[0][0].guess - winner.guess
    };
    assert!(after(bad, good) > 10.0 * after(good, bad));
    // Nobody on the other side, or nobody at all, is no match.
    for mut sides in [vec![], vec![vec![new]], vec![vec![new], vec![]]] {
        let before = sides.clone();
        learn(&mut sides, false);
        assert!(sides.iter().flatten().zip(before.iter().flatten()).all(|(a, b)| a.guess == b.guess));
        assert!(sides.iter().flatten().all(|skill| skill.unsure.is_finite()));
    }
}

#[test]
fn sides_are_even() {
    let mut random = Random::new(9);
    let (mut worst, mut plain) = (0.0_f32, 0.0_f32);
    for _ in 0..300 {
        let count = 2 + random.below(30) as usize;
        let sides = 2 + random.below(3) as usize;
        let people: Vec<Skill> =
            (0..count).map(|_| Skill { guess: random.between(5.0, 45.0), unsure: 2.0 }).collect();
        let of = fair_sides(&people, sides);
        let sizes: Vec<usize> = (0..sides).map(|side| of.iter().filter(|s| **s == side).count()).collect();
        assert!(sizes.iter().max().unwrap() - sizes.iter().min().unwrap() <= 1, "{sizes:?}");
        if sides == 2 && count.is_multiple_of(2) && count >= 8 {
            let apart = |of: &dyn Fn(usize) -> usize| {
                (0..count)
                    .map(|i| if of(i) == 0 { people[i].guess } else { -people[i].guess })
                    .sum::<f32>()
                    .abs()
            };
            worst = worst.max(apart(&|i| of[i]));
            plain = plain.max(apart(&|i| i % 2));
        }
    }
    println!(
        "two sides of 4 or more differ by {worst:.2} at most, and by {plain:.0} when they are only counted"
    );
    assert!(worst < 4.2, "{worst}");
    assert!(fair_sides(&[], 2).is_empty());
}
