use rand::seq::SliceRandom;

/// Fewer than this and the draw cannot keep its promises: with two people the
/// only possible pairing is the mutual one, where each knows what the other
/// got them.
pub const MIN_PARTICIPANTS: usize = 3;

/// Build the giver -> receiver pairing.
///
/// The ids are shuffled and then linked into a single cycle
/// (`a -> b -> c -> a`). That rules out self-assignment by construction and
/// also rules out mutual pairs: `a -> b` means b points further along the
/// chain, never back at a. Everyone lands in one ring instead of splitting
/// into little islands.
///
/// Returns `None` below `MIN_PARTICIPANTS`, because no arrangement of two
/// people satisfies both guarantees.
pub fn draw_pairs(ids: &[i64]) -> Option<Vec<(i64, i64)>> {
    if ids.len() < MIN_PARTICIPANTS {
        return None;
    }
    let mut shuffled = ids.to_vec();
    shuffled.shuffle(&mut rand::rng());

    let pairs = shuffled
        .iter()
        .zip(shuffled.iter().cycle().skip(1))
        .map(|(giver, receiver)| (*giver, *receiver))
        .collect();
    Some(pairs)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn rejects_fewer_than_three() {
        assert!(draw_pairs(&[]).is_none());
        assert!(draw_pairs(&[1]).is_none());
        assert!(draw_pairs(&[1, 2]).is_none());
    }

    #[test]
    fn nobody_draws_themselves_and_everybody_appears_once() {
        for n in 3..=25i64 {
            let ids: Vec<i64> = (1..=n).collect();
            let pairs = draw_pairs(&ids).unwrap();
            assert_eq!(pairs.len(), ids.len());

            let givers: HashSet<i64> = pairs.iter().map(|p| p.0).collect();
            let receivers: HashSet<i64> = pairs.iter().map(|p| p.1).collect();
            assert_eq!(givers.len(), ids.len());
            assert_eq!(receivers.len(), ids.len());
            assert!(pairs.iter().all(|(g, r)| g != r));
        }
    }

    /// Walking `giver -> receiver` from any starting point must visit every
    /// participant before coming back. If the draw ever split into two
    /// separate rings, this counts fewer steps than there are people.
    #[test]
    fn forms_a_single_cycle() {
        for n in 3..=25i64 {
            for _ in 0..20 {
                let ids: Vec<i64> = (1..=n).collect();
                let pairs = draw_pairs(&ids).unwrap();
                let next: std::collections::HashMap<i64, i64> = pairs.into_iter().collect();

                let start = ids[0];
                let mut cur = next[&start];
                let mut steps = 1;
                while cur != start {
                    cur = next[&cur];
                    steps += 1;
                }
                assert_eq!(steps, ids.len(), "split into more than one ring at n={n}");
            }
        }
    }

    /// No two people may draw each other. This is why `MIN_PARTICIPANTS` is
    /// three: at two the mutual pair is the only arrangement that exists.
    #[test]
    fn no_mutual_pairs() {
        for n in 3..=25i64 {
            for _ in 0..20 {
                let ids: Vec<i64> = (1..=n).collect();
                let pairs = draw_pairs(&ids).unwrap();
                let next: std::collections::HashMap<i64, i64> = pairs.iter().copied().collect();

                for (giver, receiver) in &pairs {
                    assert_ne!(
                        next[receiver], *giver,
                        "{giver} and {receiver} drew each other at n={n}"
                    );
                }
            }
        }
    }

    /// The smallest valid draw. Three people can only form one ring, so this
    /// pins the boundary where the guarantees start holding.
    #[test]
    fn three_people_form_a_valid_draw() {
        let pairs = draw_pairs(&[1, 2, 3]).unwrap();
        assert_eq!(pairs.len(), 3);
        assert!(pairs.iter().all(|(g, r)| g != r));
    }
}
