use krilla::color::rgb;
use krilla::lattice::Lattice;
use krilla::mask::{Mask, MaskType};
use krilla::num::NormalizedF32;
use krilla::page::Page;
use krilla::paint::Fill;
use krilla_macros::snapshot;

use crate::rect_to_path;

fn lattice() -> Lattice {
    let columns = vec![20.0, 50.0, 150.0, 180.0];
    let rows = vec![20.0, 50.0, 180.0];
    let grays = vec![0, 0, 0, 0, 0, 255, 255, 0, 0, 128, 128, 0];
    Lattice::new(columns, rows, grays).unwrap()
}

#[snapshot]
fn lattice_mask(page: &mut Page) {
    let mut surface = page.surface();
    let mask = {
        let mut builder = surface.stream_builder();
        let mut inside = builder.surface();
        inside.draw_lattice(lattice());
        inside.finish();
        builder.finish()
    };
    surface.push_mask(Mask::new(mask, MaskType::Luminosity));
    surface.set_fill(Some(Fill {
        paint: rgb::Color::new(0, 0, 128).into(),
        opacity: NormalizedF32::ONE,
        rule: Default::default(),
    }));
    surface.draw_path(&rect_to_path(10.0, 10.0, 190.0, 190.0));
    surface.pop();
}

#[test]
fn a_lattice_needs_a_gray_for_each_crossing_of_rising_sides() {
    let sides = |columns: &[f32], rows: &[f32], grays: usize| {
        Lattice::new(columns.to_vec(), rows.to_vec(), vec![0; grays]).is_ok()
    };
    assert!(sides(&[0.0, 1.0], &[0.0, 1.0], 4));
    assert!(!sides(&[0.0, 1.0], &[0.0, 1.0], 3));
    assert!(!sides(&[0.0], &[0.0, 1.0], 2));
    assert!(!sides(&[0.0, 0.0], &[0.0, 1.0], 4));
    assert!(!sides(&[1.0, 0.0], &[0.0, 1.0], 4));
    assert!(!sides(&[0.0, f32::NAN], &[0.0, 1.0], 4));
    assert!(!sides(&[0.0, f32::INFINITY], &[0.0, 1.0], 4));
}
