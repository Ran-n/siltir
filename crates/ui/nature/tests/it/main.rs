/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:19.658503
+ Revised: 	2026/12/27 19:49:19.658503
*/

//! Tests of the daylight and of what trees weigh on the graphics card.

use siltir_ui_nature::sky::Daylight;
use siltir_ui_nature::trees::{Detail, tree};
use siltir_ui_shared::Look;
use siltir_world::scatter::Kind;

#[test]
fn the_sun_is_up_at_noon_and_down_at_midnight() {
    assert!(Daylight::at(0.5).sun.y > 0.7);
    assert!(Daylight::at(0.0).sun.y < -0.7);
    assert!(Daylight::at(0.3).sun.y > 0.0 && Daylight::at(0.7).sun.y > 0.0);
    assert!(Daylight::at(0.5).day > 0.99 && Daylight::at(0.0).day < 0.01);
}

#[test]
fn light_changes_without_jumps() {
    let mut before = Daylight::at(0.0);
    for step in 1_u16..=2000 {
        let now = Daylight::at(f32::from(step) / 2000.0);
        assert!((now.exposure() - before.exposure()).abs() < 0.15);
        assert!(now.sun.distance(before.sun) < 0.02);
        before = now;
    }
}

#[test]
fn far_trees_are_light() {
    for look in Look::ALL {
        for kind in [Kind::Broadleaf, Kind::Pine] {
            let tree = tree(look, kind, 1, Detail::Far);
            let count = tree.wood.triangles() + tree.leaves.triangles();
            assert!(count < 600, "{look:?} {kind:?} has {count}");
        }
    }
}
