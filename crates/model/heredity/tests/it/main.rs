/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:07.872878
+ Revised: 	2026/12/27 19:49:07.872878
*/

//! Tests of how traits are passed on.

use proptest::prelude::*;
use siltir_heredity::{Chance, Heritage, STRONGEST, Trait};

#[test]
fn the_same_luck_gives_the_same_child() {
    let family = || {
        let mut chance = Chance::new(4);
        let (one, other) = (Heritage::wild(&mut chance), Heritage::wild(&mut chance));
        one.child(&other, &mut chance)
    };
    assert_eq!(family(), family());
}

#[test]
fn breeding_the_best_of_each_generation_beats_the_wild() {
    let mut chance = Chance::new(77);
    let mut parents = [Heritage::wild(&mut chance), Heritage::wild(&mut chance)];
    for _ in 0..40 {
        let mut young: Vec<Heritage> =
            (0..8).map(|_| parents[0].child(&parents[1], &mut chance)).collect();
        young.sort_by_key(|one| std::cmp::Reverse(one.shows(Trait::Bounty)));
        parents = [young[0], young[1]];
    }
    let best = parents[0].shows(Trait::Bounty);
    assert!(best > 60, "forty generations only reached {best}");
}

proptest! {
    #[test]
    fn traits_never_leave_their_range(start in any::<u64>()) {
        let mut chance = Chance::new(start);
        let mut one = Heritage::wild(&mut chance);
        for _ in 0..60 {
            one = one.child(&one, &mut chance);
        }
        for which in Trait::ALL {
            prop_assert!(one.shows(which) <= STRONGEST);
        }
    }
}
