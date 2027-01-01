use std::collections::BinaryHeap;

/// Best `limit` matches by name prefix, word prefix, substring, other terms, then English.
/// Each key supplies lowercase search lines (name first), English fallback and tie-breaking tier.
pub fn rank<T>(rows: &[T], query: &str, limit: usize, key: impl Fn(&T) -> (&str, &str, u8)) -> Vec<usize> {
    let query = query.trim().to_lowercase();
    if query.is_empty() {
        return Vec::new();
    }
    let class = |search: &str, english: &str| {
        let (name, terms) = search.split_once('\n').unwrap_or((search, ""));
        if name.starts_with(&query) {
            Some(0)
        } else if name.split(|c: char| !c.is_alphanumeric()).any(|word| word.starts_with(&query)) {
            Some(1)
        } else if name.contains(&query) {
            Some(2)
        } else if terms.contains(&query) {
            Some(3)
        } else {
            english.contains(&query).then_some(4)
        }
    };
    let mut ranked = BinaryHeap::new();
    for (at, row) in rows.iter().enumerate() {
        let (search, english, tier) = key(row);
        let Some(class) = class(search, english) else { continue };
        let candidate = (class, tier, at);
        if ranked.len() < limit {
            ranked.push(candidate);
        } else if let Some(mut worst) = ranked.peek_mut()
            && candidate < *worst
        {
            *worst = candidate;
        }
    }
    ranked.into_sorted_vec().into_iter().map(|(.., at)| at).collect()
}

#[cfg(test)]
mod tests {
    fn rank(rows: &[(&str, &str, u8)], query: &str) -> Vec<usize> {
        super::rank(rows, query, rows.len(), |&(search, english, tier)| (search, english, tier))
    }

    #[test]
    fn a_name_it_starts_ranks_over_a_word_a_word_over_a_part_and_another_name_last() {
        let rows = [
            ("gears 5", "", 1),
            ("gears of war 4\ngow4\ngears 4", "", 1),
            ("hogwarts legacy", "", 1),
            ("war gears", "", 1),
            ("alpha\nwar", "", 1),
        ];
        assert_eq!(rank(&rows, "gears"), [0, 1, 3]);
        assert_eq!(rank(&rows, "war"), [3, 1, 2, 4]);
        assert_eq!(rank(&rows, "gow"), [1]);
        assert_eq!(rank(&rows, "  "), Vec::<usize>::new());
    }

    #[test]
    fn the_best_fifty_include_late_matches_and_break_ties_in_input_order() {
        let mut rows = vec![("else", "map", 0); 10_000];
        rows.extend([("map", "", 1), ("the map", "", 0), ("map", "", 0), ("pin\nmap", "", 0)]);
        let best = super::rank(&rows, "map", 50, |&row| row);
        assert_eq!(best, [10_002, 10_000, 10_001, 10_003].into_iter().chain(0..46).collect::<Vec<_>>());
    }

    #[test]
    fn a_lower_tier_comes_first_among_equals() {
        let rows = [("doom", "", 2), ("doom eternal", "", 0)];
        assert_eq!(rank(&rows, "DOOM"), [1, 0]);
    }

    #[test]
    fn english_comes_after_every_word_in_the_language() {
        let rows = [("прокси", "proxy", 0), ("язык\nпрокси сервера", "language", 1), ("трей", "close to tray\nproxy", 0)];
        assert_eq!(rank(&rows, "прокси"), [0, 1]);
        assert_eq!(rank(&rows, "proxy"), [0, 2]);
    }
}
