use rand::seq::SliceRandom;

/// Build the giver -> receiver pairing.
///
/// The ids are shuffled and then linked into a single cycle
/// (`a -> b -> c -> a`). That rules out self-assignment by construction and,
/// for 3+ participants, also rules out mutual pairs: everyone ends up in one
/// chain instead of split into little islands.
pub fn draw_pairs(ids: &[i64]) -> Option<Vec<(i64, i64)>> {
    if ids.len() < 2 {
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
    fn rejects_fewer_than_two() {
        assert!(draw_pairs(&[]).is_none());
        assert!(draw_pairs(&[1]).is_none());
    }

    #[test]
    fn nobody_draws_themselves_and_everybody_appears_once() {
        for n in 2..=25i64 {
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

    #[test]
    fn forms_a_single_cycle() {
        let ids: Vec<i64> = (1..=10).collect();
        let pairs = draw_pairs(&ids).unwrap();
        let next: std::collections::HashMap<i64, i64> = pairs.into_iter().collect();

        let start = ids[0];
        let mut cur = next[&start];
        let mut steps = 1;
        while cur != start {
            cur = next[&cur];
            steps += 1;
        }
        assert_eq!(steps, ids.len());
    }
}
